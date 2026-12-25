//! API configuration parsed from environment variables. See `docs/env.md`.

use jiff::tz::TimeZone;
use neighborhood_assistant::{ApiKey, ModelConfig, model_url};
use neighborhood_core::{Environment, GateSettings, LogLevel};
use neighborhood_database::{DbConfig, Env, EnvError, EnvParser};
use neighborhood_middleware::origin;
use neighborhood_push::{Contact, PushConfig, VapidKey};

use crate::helpers::auth::IdentityConfig;

/// RSAuth's secrets in `.env.sample`, which everyone can read.
const SAMPLE_AUTH: [(&str, &str); 4] = [
    ("AUTH_SETUP_TOKEN", "local-setup-token-change-me"),
    (
        "AUTH_ENCRYPTION_KEY",
        "toVH6mF5tLh_wEFpIkuN6xDUtFLanWvwqoTCtDy-Jv4",
    ),
    ("AUTH_OPAQUE_SETUP", SAMPLE_OPAQUE_SETUP),
    ("AUTH_OPAQUE_SETUP_PREVIOUS", SAMPLE_OPAQUE_SETUP),
];
const SAMPLE_OPAQUE_SETUP: &str = "opaque-v1:WSw6lCyyEEoHyikgt6hWSW033-5axKpy4QWJ1qzT1a5bCf5kzdEXv0u7a6vjDeCTLe49zMWiX5eRwSX0gw7ttvORLrbRslVGBMpL4pa36zFGaCeT5N3KEMiE0BZQCtMB_kVfN2y4Cv2Y__Bh7NAEhfM30T20zxf4f4xF8OODS1w";

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub environment: Environment,
    pub host: String,
    pub port: u16,
    pub log_level: LogLevel,
    pub auto_migrate: bool,
    /// Exact origins browsers may call the API from, besides localhost in `local`.
    pub cors_allowed_origins: Vec<String>,
    pub db: DbConfig,
    pub gate: GateSettings,
    /// `None` leaves push off.
    pub push: Option<PushConfig>,
    /// `None` leaves the assistant off.
    pub model: Option<ModelConfig>,
    pub identity: IdentityConfig,
}

const INVALID: &str = "api.config.env.invalid";

impl AppConfig {
    pub fn parse(env: &Env) -> Result<Self, EnvError> {
        let mut parser = EnvParser::new(env);
        let environment = parser.parse::<Environment>("ENVIRONMENT");
        let host = parser
            .optional("HOST")
            .unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = parser.parse_or::<u16>("PORT", 3000);
        let log_level = parser.parse_or("LOG_LEVEL", LogLevel::Info);
        let auto_migrate = parser.parse_or("AUTO_MIGRATE", true);
        let cors_entries = parser
            .optional("CORS_ALLOWED_ORIGINS")
            .map(|value| comma_list(&value))
            .unwrap_or_default();
        let cors_allowed_origins: Vec<String> = cors_entries
            .iter()
            .filter_map(|entry| origin(entry))
            .collect();

        if port == 0 {
            parser.reject("PORT");
        }
        // One bad entry refuses the whole list, so a typo never narrows or widens it unnoticed.
        if cors_allowed_origins.len() != cors_entries.len() {
            parser.reject("CORS_ALLOWED_ORIGINS");
        }
        let zone = parser
            .optional("COMMUNITY_TIME_ZONE")
            .map_or(Ok(TimeZone::UTC), |name| TimeZone::get(&name));
        if zone.is_err() {
            parser.reject("COMMUNITY_TIME_ZONE");
        }
        let retention_days = parser.parse_or::<u16>("VISITOR_RETENTION_DAYS", 90);
        if retention_days == 0 {
            parser.reject("VISITOR_RETENTION_DAYS");
        }
        let push = push(&mut parser);
        let model = model(&mut parser);
        let identity = IdentityConfig::parse(env);
        for field in identity.as_ref().err().into_iter().flatten() {
            parser.reject(field.as_str());
        }
        // RSAuth leaves SMTP settings to its optional mailer. This binary has no mailer.
        for name in env
            .vars()
            .keys()
            .filter(|name| name.starts_with("AUTH_SMTP_"))
        {
            parser.reject(name);
        }
        if !environment.is_local() {
            for (name, sample) in SAMPLE_AUTH {
                // RSAuth also reads padded base64url.
                let value = parser.optional(name).unwrap_or_default();
                if value.trim_end_matches('=') == sample {
                    parser.reject(name);
                }
            }
        }
        parser.finish(INVALID)?;
        let invalid = |fields: Vec<String>| EnvError {
            key: INVALID,
            fields,
        };

        Ok(Self {
            environment,
            host,
            port,
            log_level,
            auto_migrate,
            cors_allowed_origins,
            db: DbConfig::parse(env)?,
            gate: GateSettings {
                zone: zone.map_err(|_| invalid(vec!["COMMUNITY_TIME_ZONE".to_owned()]))?,
                retention_days,
            },
            push,
            model,
            identity: identity.map_err(invalid)?,
        })
    }
}

/// Push needs both a key and a contact. Without either, it is off.
fn push(parser: &mut EnvParser) -> Option<PushConfig> {
    let key = parser.optional("PUSH_KEY");
    let contact = parser.optional("PUSH_CONTACT");
    let private_hosts = parser
        .optional("PUSH_PRIVATE_HOSTS")
        .map(|value| comma_list(&value.to_lowercase()))
        .unwrap_or_default();
    if key.is_none() && contact.is_none() {
        return None;
    }
    let key = key.and_then(|key| VapidKey::parse(&key));
    if key.is_none() {
        parser.reject("PUSH_KEY");
    }
    let contact = contact.and_then(|contact| Contact::parse(&contact));
    if contact.is_none() {
        parser.reject("PUSH_CONTACT");
    }
    Some(PushConfig {
        key: key?,
        contact: contact?,
        private_hosts,
    })
}

/// The assistant needs an address and a model. Without either, it is off.
fn model(parser: &mut EnvParser) -> Option<ModelConfig> {
    let url = parser.optional("AI_URL");
    let model = parser.optional("AI_MODEL");
    let key = parser.optional("AI_KEY");
    if url.is_none() && model.is_none() {
        return None;
    }
    let url = url.and_then(|url| model_url(&url));
    if url.is_none() {
        parser.reject("AI_URL");
    }
    if model.is_none() {
        parser.reject("AI_MODEL");
    }
    let parsed = key.as_deref().map(ApiKey::parse);
    if parsed.as_ref().is_some_and(Option::is_none) {
        parser.reject("AI_KEY");
    }
    Some(ModelConfig {
        url: url?,
        model: model?,
        key: parsed.flatten(),
    })
}

fn comma_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DB: [(&str, &str); 5] = [
        ("DB_HOST", "localhost"),
        ("DB_PORT", "5432"),
        ("DB_NAME", "neighborhood"),
        ("DB_USER", "postgres"),
        ("DB_PASSWORD", "postgres"),
    ];

    const AUTH: [(&str, &str); 3] = [
        ("AUTH_PUBLIC_URL", "https://api.example.com"),
        (
            "AUTH_ENCRYPTION_KEY",
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8",
        ),
        (
            "AUTH_OPAQUE_SETUP",
            "opaque-v1:DWw2ywi8Dh-RJfqFNs_5RsxkbfyeQfn5uUZ6DPW3pkHGIpx6KDC6CMycZvafzNOKMm0cLNC9enf4uefaWHRcnVzp6m0XugmQTKiPo9eiXpGWtTxyqXb22LY1zFzRNIUBaLHB6pTEXh-qd-WVYYuuKi9K78YrnwDT9MRKZbpxPXs",
        ),
    ];

    fn env(extra: &[(&str, &str)]) -> Env {
        DB.iter()
            .chain(&AUTH)
            .chain(extra)
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn refuses_the_sample_auth_secrets_outside_local() {
        let sample = include_str!("../../.env.sample");
        for (name, value) in SAMPLE_AUTH {
            let parse = |environment| {
                AppConfig::parse(&env(&[("ENVIRONMENT", environment), (name, value)]))
            };
            assert!(parse("local").is_ok(), "{name}");
            assert_eq!(parse("production").expect_err("refused").fields, [name]);
            assert!(sample.contains(&format!("{}={value}\n", name.trim_end_matches("_PREVIOUS"))));
        }
    }

    #[test]
    fn refuses_unsupported_smtp_settings() {
        let mut error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            ("AUTH_SMTP_URL", "smtp://example.com"),
            ("AUTH_SMTP_FROM", ""),
        ]))
        .expect_err("SMTP settings must stop startup");
        error.fields.sort_unstable();
        assert_eq!(error.fields, ["AUTH_SMTP_FROM", "AUTH_SMTP_URL"]);
    }

    #[test]
    fn applies_defaults() {
        let config = AppConfig::parse(&env(&[("ENVIRONMENT", "local")])).expect("valid");
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.log_level, LogLevel::Info);
        assert_eq!(config.gate.zone, TimeZone::UTC);
        assert_eq!(config.gate.retention_days, 90);
        assert!(config.auto_migrate);
        assert!(config.cors_allowed_origins.is_empty());
    }

    #[test]
    fn parses_auto_migrate() {
        let parse = |value| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", "production"),
                ("AUTO_MIGRATE", value),
            ]))
        };
        assert!(parse("true").expect("enabled").auto_migrate);
        assert!(!parse("false").expect("manual mode").auto_migrate);
        assert_eq!(
            parse("never").expect_err("invalid").fields,
            ["AUTO_MIGRATE"]
        );
    }

    #[test]
    fn reads_the_community() {
        let config = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            ("COMMUNITY_TIME_ZONE", "Asia/Kolkata"),
            ("VISITOR_RETENTION_DAYS", "30"),
        ]))
        .expect("valid");
        assert_eq!(config.gate.zone.iana_name(), Some("Asia/Kolkata"));
        assert_eq!(config.gate.retention_days, 30);

        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            ("COMMUNITY_TIME_ZONE", "Asia/Atlantis"),
            ("VISITOR_RETENTION_DAYS", "0"),
        ]))
        .expect_err("invalid");
        assert_eq!(
            error.fields,
            vec!["COMMUNITY_TIME_ZONE", "VISITOR_RETENTION_DAYS"]
        );
    }

    #[test]
    fn the_assistant_needs_an_address_and_a_model() {
        let parse = |extra: &[(&str, &str)]| {
            let local = [("ENVIRONMENT", "local")];
            AppConfig::parse(&env(&[&local, extra].concat()))
        };
        assert!(parse(&[]).expect("valid").model.is_none());
        let local = [
            ("AI_URL", "http://localhost:11434/v1"),
            ("AI_MODEL", "small"),
        ];
        let model = parse(&local).expect("valid").model;
        assert!(model.expect("on").key.is_none());
        for (extra, field) in [
            (vec![local[0]], "AI_MODEL"),
            (vec![local[1]], "AI_URL"),
            (vec![("AI_URL", "localhost"), local[1]], "AI_URL"),
            (vec![local[0], local[1], ("AI_KEY", "two\nlines")], "AI_KEY"),
        ] {
            let error = parse(&extra).expect_err("refused");
            assert_eq!(error.fields, [field]);
        }
    }

    #[test]
    fn push_needs_a_key_and_a_contact() {
        let key = VapidKey::generate().expect("a key");
        let parse = |extra: &[(&str, &str)]| {
            AppConfig::parse(&env(&[&[("ENVIRONMENT", "local")], extra].concat()))
        };
        assert!(parse(&[]).expect("valid").push.is_none());
        let push = parse(&[
            ("PUSH_KEY", &key),
            ("PUSH_CONTACT", "mailto:admin@example.com"),
            ("PUSH_PRIVATE_HOSTS", "Push.lan, 10.0.0.5"),
        ]);
        let push = push.expect("valid").push.expect("on");
        assert_eq!(push.private_hosts, ["push.lan", "10.0.0.5"]);
        for (extra, field) in [
            (("PUSH_KEY", key.as_str()), "PUSH_CONTACT"),
            (("PUSH_CONTACT", "mailto:admin@example.com"), "PUSH_KEY"),
        ] {
            assert_eq!(parse(&[extra]).expect_err("incomplete").fields, [field]);
        }
    }

    #[test]
    fn requires_the_settings_of_sign_in() {
        for (missing, _) in AUTH {
            let env: Env = DB
                .iter()
                .chain(&AUTH)
                .chain(&[("ENVIRONMENT", "local")])
                .filter(|(name, _)| *name != missing)
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect();
            let error = AppConfig::parse(&env).expect_err("incomplete");
            assert_eq!(error.fields, [missing]);
        }
    }

    #[test]
    fn reports_invalid_values() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "qa"),
            ("PORT", "http"),
            ("LOG_LEVEL", "loud"),
        ]))
        .expect_err("invalid");
        assert_eq!(error.fields, vec!["ENVIRONMENT", "PORT", "LOG_LEVEL"]);
    }

    #[test]
    fn splits_cors_origins() {
        let config = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com, tauri://localhost,",
            ),
        ]))
        .expect("valid");
        assert_eq!(
            config.cors_allowed_origins,
            vec!["https://app.example.com", "tauri://localhost"]
        );
    }

    #[test]
    fn refuses_cors_entries_that_are_not_origins() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com,.example.org",
            ),
        ]))
        .expect_err("refused");
        assert_eq!(error.fields, vec!["CORS_ALLOWED_ORIGINS"]);
    }
}

//! HTTP server, and one-shot commands that apply migrations or make a new `AUTH_OPAQUE_SETUP`
//! or `PUSH_KEY`.

use std::process::ExitCode;

use neighborhood_api::helpers::auth::opaque_setup;
use neighborhood_api::helpers::bootstrap::ApiContext;
use neighborhood_api::helpers::serve::{Limits, serve as serve_app};
use neighborhood_core::BoxError;
use neighborhood_database::operations::migrate;
use neighborhood_push::VapidKey;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<ExitCode, BoxError> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => Ok(run().await),
        (Some(command), None) if command == "migrate" => Ok(migrate::execute().await),
        (Some(command), None) if command == "opaque-setup" => {
            #[expect(clippy::print_stdout, reason = "the output of the command")]
            {
                println!("{}", opaque_setup());
            }
            Ok(ExitCode::SUCCESS)
        }
        (Some(command), None) if command == "push-key" => {
            let key = VapidKey::generate().map_err(|_| "no random numbers")?;
            #[expect(clippy::print_stdout, reason = "the output of the command")]
            {
                println!("{key}");
            }
            Ok(ExitCode::SUCCESS)
        }
        _ => Err("usage: server [migrate | opaque-setup | push-key]".into()),
    }
}

async fn run() -> ExitCode {
    let context = match ApiContext::create().await {
        Ok(context) => context,
        Err(error) => {
            #[expect(
                clippy::print_stderr,
                reason = "the logger is not installed yet, so stderr is the only output"
            )]
            {
                eprintln!("api.server.start.failed {error}");
            }
            return ExitCode::FAILURE;
        }
    };

    match serve(context).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(error = %error, "api.server.failed");
            ExitCode::FAILURE
        }
    }
}

async fn serve(context: ApiContext) -> Result<(), BoxError> {
    let ApiContext {
        config,
        app,
        db,
        mut background,
        newsroom,
    } = context;
    let listener = TcpListener::bind((config.host.as_str(), config.port)).await?;
    tracing::info!(
        host = config.host,
        port = config.port,
        environment = %config.environment,
        "api.server.listening"
    );

    // Streams end first, or they would hold up the shutdown until its limit.
    let stop = async {
        shutdown().await;
        newsroom.interrupt();
    };
    serve_app(listener, app, Limits::default(), stop).await?;

    background.shutdown().await;
    db.close().await;
    tracing::info!("api.server.stopped");
    Ok(())
}

/// Resolves on Ctrl+C or SIGTERM so in-flight requests can finish.
async fn shutdown() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(error = %error, "api.server.signal.unavailable");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => tracing::info!(signal = "SIGINT", "api.server.shutdown"),
        () = terminate => tracing::info!(signal = "SIGTERM", "api.server.shutdown"),
    }
}

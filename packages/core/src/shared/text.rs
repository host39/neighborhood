//! Validation of text people type.

use crate::shared::errors::{DomainError, DomainResult};

const PHONE_MIN: usize = 5;
const PHONE_MAX: usize = 24;

/// `value` without surrounding whitespace, on one line, 1 to `max` characters.
pub fn line(field: &'static str, value: &str, max: usize) -> DomainResult<String> {
    checked(field, value, max, |character| character.is_control())
}

/// Like [`line`], with line breaks and tabs.
pub fn paragraph(field: &'static str, value: &str, max: usize) -> DomainResult<String> {
    checked(field, value, max, |character| {
        character.is_control() && !matches!(character, '\n' | '\r' | '\t')
    })
}

/// [`paragraph`] that may be left out: blank text is `None`.
pub fn optional_paragraph(
    field: &'static str,
    value: Option<&str>,
    max: usize,
) -> DomainResult<Option<String>> {
    value
        .filter(|text| !text.trim().is_empty())
        .map(|text| paragraph(field, text, max))
        .transpose()
}

/// Blank text counts as absent.
pub fn optional_line(
    field: &'static str,
    value: Option<&str>,
    max: usize,
) -> DomainResult<Option<String>> {
    value
        .filter(|text| !text.trim().is_empty())
        .map(|text| line(field, text, max))
        .transpose()
}

pub fn phone(phone: &str) -> DomainResult<String> {
    let digits = phone.bytes().filter(u8::is_ascii_digit).count();
    let shaped = phone.len() <= PHONE_MAX
        && digits >= PHONE_MIN
        && phone.bytes().enumerate().all(|(index, byte)| match byte {
            b'+' => index == 0,
            b'0'..=b'9' | b' ' | b'-' | b'(' | b')' => true,
            _ => false,
        });
    if shaped {
        Ok(phone.to_owned())
    } else {
        Err(
            DomainError::validation("Enter a phone number, for example +91 98765 43210.")
                .with_field("phone"),
        )
    }
}

/// A blank phone number counts as absent.
pub fn optional_phone(value: Option<&str>) -> DomainResult<Option<String>> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(phone)
        .transpose()
}

fn checked(
    field: &'static str,
    value: &str,
    max: usize,
    refused: impl Fn(char) -> bool,
) -> DomainResult<String> {
    let value = value.trim();
    let problem = if value.is_empty() {
        "This field is required.".to_owned()
    } else if value.chars().count() > max {
        format!("Use at most {max} characters.")
    } else if value.chars().any(refused) {
        "This field has characters that cannot be used.".to_owned()
    } else {
        return Ok(value.to_owned());
    };
    Err(DomainError::validation(problem).with_field(field))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_counts_characters() {
        assert_eq!(line("name", "  Zoë ", 3).expect("valid"), "Zoë");
        assert!(line("name", "four", 3).is_err());
        assert!(line("name", " \n ", 3).is_err());
    }

    #[test]
    fn only_paragraphs_keep_line_breaks() {
        assert!(line("name", "a\nb", 9).is_err());
        assert_eq!(paragraph("body", "a\nb", 9).expect("valid"), "a\nb");
        assert!(paragraph("body", "a\0b", 9).is_err());
    }

    #[test]
    fn blank_optional_text_is_absent() {
        assert_eq!(
            optional_paragraph("note", Some("  "), 9).expect("valid"),
            None
        );
        assert_eq!(optional_paragraph("note", None, 9).expect("valid"), None);
    }
}

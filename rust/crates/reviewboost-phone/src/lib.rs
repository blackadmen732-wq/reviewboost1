//! Phone numbers: the strict E.164 rule (`frontend/lib/server/sms/phone.ts`) and the list and
//! provider rules built on it (`frontend/lib/server/integrations/normalize.ts`). Hashing and encryption of the
//! result stay in Node.

use reviewboost_js as js;

/// Why a number was rejected. The messages are the TypeScript ones, word for word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhoneError {
    /// The input was not a string.
    Required,
    /// The default country calling code is not one to three digits.
    InvalidCallingCode,
    /// No `+`, no `00`, and no usable default calling code for plain digits.
    NotInternational,
    /// The result is not `+` and 8 to 15 digits starting with 1 to 9.
    NotE164,
}

impl PhoneError {
    /// The message `PhoneNormalizationError` carries.
    pub const fn message(self) -> &'static str {
        match self {
            Self::Required => "Phone number is required.",
            Self::InvalidCallingCode => "Invalid default country calling code.",
            Self::NotInternational => {
                "Phone number must be in international format, e.g. +15551234567." // recorded-literal: the message phone.ts throws
            }
            Self::NotE164 => "Phone number is not a valid E.164 number.",
        }
    }
}

impl core::fmt::Display for PhoneError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for PhoneError {}

/// `input.trim().replace(/[\s()\-.]/g, "")`.
fn strip_separators(input: &str) -> String {
    js::trim(input)
        .chars()
        .filter(|&c| !(js::is_space(c) || matches!(c, '(' | ')' | '-' | '.')))
        .collect()
}

/// `/^\+[1-9]\d{7,14}$/`.
pub fn is_e164(s: &str) -> bool {
    let b = s.as_bytes();
    (9..=16).contains(&b.len())
        && b[0] == b'+'
        && (b'1'..=b'9').contains(&b[1])
        && b[2..].iter().all(u8::is_ascii_digit)
}

fn all_ascii_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A number in E.164 form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedPhone {
    /// `+` and digits.
    pub e164: String,
    /// The last four digits.
    pub last_four: String,
}

/// Port of `normalizePhone`. `default_country_calling_code` is the option as JavaScript sees
/// it: `None` and `Some("")` both mean no default.
pub fn normalize_phone(
    input: &str,
    default_country_calling_code: Option<&str>,
) -> Result<NormalizedPhone, PhoneError> {
    let cleaned = strip_separators(input);
    let candidate = if cleaned.starts_with('+') {
        cleaned
    } else if let Some(rest) = cleaned.strip_prefix("00") {
        format!("+{rest}")
    } else if let Some(cc) =
        default_country_calling_code.filter(|cc| !cc.is_empty() && all_ascii_digits(&cleaned))
    {
        let cc = cc.strip_prefix('+').unwrap_or(cc);
        if !(1..=3).contains(&cc.len()) || !all_ascii_digits(cc) {
            return Err(PhoneError::InvalidCallingCode);
        }
        let national = cleaned.strip_prefix('0').unwrap_or(&cleaned);
        format!("+{cc}{national}")
    } else {
        return Err(PhoneError::NotInternational);
    };
    if !is_e164(&candidate) {
        return Err(PhoneError::NotE164);
    }
    let last_four = candidate[candidate.len() - 4..].to_string();
    Ok(NormalizedPhone {
        e164: candidate,
        last_four,
    })
}

/// Which number a provider's or a list's phone cell stands for, or why none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhoneE164 {
    /// A usable number.
    Ok(String),
    /// Blank or not a string.
    Missing,
    /// Present but not a number we will text.
    Invalid,
}

/// `usableCallingCode`: one to three digits, or nothing.
fn usable_calling_code(raw: Option<&str>) -> Option<&str> {
    raw.filter(|r| (1..=3).contains(&r.len()) && all_ascii_digits(r))
}

/// Port of `providerPhoneE164`.
pub fn provider_phone_e164(
    raw: Option<&str>,
    default_country_calling_code: Option<&str>,
) -> PhoneE164 {
    let Some(raw) = raw.filter(|r| !js::trim(r).is_empty()) else {
        return PhoneE164::Missing;
    };
    match normalize_phone(raw, usable_calling_code(default_country_calling_code)) {
        Ok(n) => PhoneE164::Ok(n.e164),
        Err(_) => PhoneE164::Invalid,
    }
}

/// `/^[2-9]\d{2}[2-9]\d{6}$/`: a North American area code and exchange.
fn is_nanp_national(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().all(u8::is_ascii_digit)
        && (b'2'..=b'9').contains(&b[0])
        && (b'2'..=b'9').contains(&b[3])
}

/// Port of `listPhoneE164`: for North America a national number is exactly ten digits,
/// optionally after a leading 1; other countries use the provider rule.
pub fn list_phone_e164(raw: Option<&str>, default_country_calling_code: Option<&str>) -> PhoneE164 {
    let Some(text) = raw.filter(|r| !js::trim(r).is_empty()) else {
        return PhoneE164::Missing;
    };
    let cleaned = strip_separators(text);
    if usable_calling_code(default_country_calling_code) == Some("1") || cleaned.starts_with("+1") {
        let digits = if let Some(rest) = cleaned.strip_prefix("+1") {
            rest
        } else if cleaned.starts_with('+') || cleaned.starts_with("00") {
            return provider_phone_e164(raw, default_country_calling_code);
        } else if cleaned.encode_utf16().count() == 11 && cleaned.starts_with('1') {
            &cleaned[1..]
        } else {
            &cleaned
        };
        if !is_nanp_national(digits) {
            return PhoneE164::Invalid;
        }
        return provider_phone_e164(Some(&format!("+1{digits}")), default_country_calling_code);
    }
    provider_phone_e164(raw, default_country_calling_code)
}

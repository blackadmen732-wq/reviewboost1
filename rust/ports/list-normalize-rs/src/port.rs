//! The Rust port of the pure parts of `lib/server/integrations/normalize.ts`.
//!
//! The rules live in `rust/crates`. `nameDigest`, `normalizeProviderPhone` and
//! `normalizeListPhone` stay in TypeScript: they read the environment and use the server's keys.

#![forbid(unsafe_code)]

use crate::js;
use reviewboost_names as names;
use reviewboost_phone as phone;

/// Port of `cleanName` (`lib/server/integrations/normalize.ts:18`). A value, not an
/// `Option<String>`, because the TypeScript returns `null`, and `None` crosses as `undefined`.
pub fn clean_name(raw: Option<String>) -> Result<serde_json::Value, String> {
    Ok(raw
        .as_deref()
        .and_then(names::clean_name)
        .map_or(serde_json::Value::Null, serde_json::Value::String))
}

fn e164_json(result: phone::PhoneE164) -> serde_json::Value {
    match result {
        phone::PhoneE164::Ok(e164) => serde_json::json!({ "kind": "ok", "e164": e164 }),
        phone::PhoneE164::Missing => serde_json::json!({ "kind": "missing" }),
        phone::PhoneE164::Invalid => serde_json::json!({ "kind": "invalid" }),
    }
}

/// Port of `providerPhoneE164` (`lib/server/integrations/normalize.ts:60`).
pub fn provider_phone_e164(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<serde_json::Value, String> {
    Ok(e164_json(phone::provider_phone_e164(
        raw.as_deref(),
        default_country_calling_code.as_deref(),
    )))
}

/// Port of `listPhoneE164` (`lib/server/integrations/normalize.ts:89`).
pub fn list_phone_e164(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<serde_json::Value, String> {
    Ok(e164_json(phone::list_phone_e164(
        raw.as_deref(),
        default_country_calling_code.as_deref(),
    )))
}

/// Port of `displayHint` (`lib/server/integrations/normalize.ts:125`). The answer is a string
/// value, not a `String`, because its 80-unit cut can leave half an emoji, as JavaScript does.
pub fn display_hint(
    name: Option<String>,
    phone: Option<String>,
) -> Result<serde_json::Value, String> {
    Ok(names::display_hint(name.as_deref(), phone.as_deref())
        .map_or(serde_json::Value::Null, |units| js::utf16_string(&units)))
}

//! The Rust port of `normalizePhone` in `lib/server/sms/phone.ts`.
//!
//! The rule lives in `rust/crates`. `phoneHash` and `toStoredPhone` stay in
//! TypeScript: they use the server's keys, which never cross into Rust.

#![forbid(unsafe_code)]

use crate::js;
use serde_json::Value;

/// JavaScript truthiness for the values JSON can carry.
fn truthy(v: &Value) -> bool {
    if js::is_undefined(v) {
        return false;
    }
    if let Some(n) = js::as_number(v) {
        return n != 0.0 && !n.is_nan();
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `options?.defaultCountryCallingCode`, as JavaScript reads it.
fn calling_code(options: Option<&Value>) -> Value {
    match options {
        Some(o @ Value::Object(map))
            if js::string_units(o).is_none()
                && js::as_number(o).is_none()
                && !js::is_undefined(o) =>
        {
            map.get("defaultCountryCallingCode")
                .cloned()
                .unwrap_or_else(js::undefined)
        }
        _ => js::undefined(),
    }
}

/// Port of `normalizePhone` (`lib/server/sms/phone.ts:41`).
pub fn normalize_phone(input: String, options: Option<Value>) -> Result<Value, String> {
    let cc_value = calling_code(options.as_ref());
    let cc: Option<String> = if truthy(&cc_value) {
        match js::string_units(&cc_value) {
            Some(units) => Some(String::from_utf16_lossy(&units)),
            None => {
                // `options.defaultCountryCallingCode.replace(...)` on a truthy non-string. It
                // throws only on the plain-digits path, which is the only path that reads it.
                let cleaned: String = reviewboost_js::trim(&input)
                    .chars()
                    .filter(|&c| {
                        !(reviewboost_js::is_space(c) || matches!(c, '(' | ')' | '-' | '.'))
                    })
                    .collect();
                let digits_path = !cleaned.starts_with('+')
                    && !cleaned.starts_with("00")
                    && !cleaned.is_empty()
                    && cleaned.bytes().all(|b| b.is_ascii_digit());
                if digits_path {
                    return Err(
                        "TypeError: options.defaultCountryCallingCode.replace is not a function"
                            .into(),
                    );
                }
                None
            }
        }
    } else {
        None
    };
    let n = reviewboost_phone::normalize_phone(&input, cc.as_deref())
        .map_err(|e| e.message().to_string())?;
    Ok(serde_json::json!({ "e164": n.e164, "lastFour": n.last_four }))
}

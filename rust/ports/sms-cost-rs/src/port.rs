//! The Rust port of `lib/server/sms/cost.ts`.
//!
//! The arithmetic lives in `rust/crates`. This adapter reads the rate the way
//! JavaScript does (a missing field is `undefined`, a `null` rate throws a `TypeError`, the
//! currency is matched after `String()` coercion) and shapes the answer like the TypeScript.

#![forbid(unsafe_code)]

use crate::js;
use reviewboost_cost::{self as cost, CostError, MessageCost};
use serde_json::Value;

/// `String(value)` for the values a JSON rate can hold, enough to run `/^[A-Z]{3}$/` on it.
fn js_to_string(value: &Value) -> String {
    if js::is_undefined(value) {
        return "undefined".into();
    }
    match value {
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|v| match v {
                Value::Null => String::new(),
                v if js::is_undefined(v) => String::new(),
                v => js_to_string(v),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if let Some(n) = js::as_number(value) {
                js::number_to_string(n)
            } else if let Some(units) = js::string_units(value) {
                String::from_utf16_lossy(&units)
            } else if o.len() == 1 && o.contains_key("$bigint") {
                o["$bigint"].as_str().unwrap_or_default().to_string()
            } else {
                "[object Object]".into()
            }
        }
    }
}

/// The parts of `rate` the TypeScript reads, read the way JavaScript reads them.
struct Rate<'a> {
    micros: f64,
    micros_value: Value,
    currency: String,
    currency_value: Value,
    _rate: &'a Value,
}

fn read_rate(rate: &Value) -> Result<Rate<'_>, String> {
    if rate.is_null() || js::is_undefined(rate) {
        let what = if rate.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {what} (reading 'perSegmentMicros')"
        ));
    }
    let field = |name: &str| -> Value {
        match rate {
            Value::Object(o)
                if js::string_units(rate).is_none() && js::as_number(rate).is_none() =>
            {
                o.get(name).cloned().unwrap_or_else(js::undefined)
            }
            _ => js::undefined(),
        }
    };
    let micros_value = field("perSegmentMicros");
    let currency_value = field("currency");
    Ok(Rate {
        // `Number.isSafeInteger` is false for anything that is not a number.
        micros: js::as_number(&micros_value).unwrap_or(f64::NAN),
        currency: js_to_string(&currency_value),
        micros_value,
        currency_value,
        _rate: rate,
    })
}

fn checked(rate: &Value) -> Result<Rate<'_>, String> {
    let r = read_rate(rate)?;
    cost::check_rate(r.micros, &r.currency).map_err(|e| e.message().to_string())?;
    Ok(r)
}

fn estimate_json(e: &MessageCost, rate: &Rate<'_>) -> Value {
    serde_json::json!({
        "encoding": e.info.encoding.as_str(),
        "unitCount": e.info.unit_count,
        "segments": e.info.segments,
        "perSegmentMicros": rate.micros_value,
        "totalMicros": js::number(e.total_micros),
        "currency": rate.currency_value,
    })
}

fn error(e: CostError) -> String {
    e.message().to_string()
}

/// Port of `estimateMessageCost` (`lib/server/sms/cost.ts:65`).
pub fn estimate_message_cost(text: String, rate: Value) -> Result<Value, String> {
    let r = checked(&rate)?;
    let e = cost::estimate_message_cost(&text, r.micros, &r.currency).map_err(error)?;
    Ok(estimate_json(&e, &r))
}

/// Port of `previewCost` (`lib/server/sms/cost.ts:91`).
pub fn preview_cost(bodies: Vec<String>, rate: Value) -> Result<Value, String> {
    let r = checked(&rate)?;
    let p = cost::preview_cost(&bodies, r.micros, &r.currency).map_err(error)?;
    Ok(serde_json::json!({
        "recipients": p.per_recipient.len(),
        "totalSegments": js::number(p.total_segments),
        "totalMicros": js::number(p.total_micros),
        "currency": r.currency_value,
        "perRecipient": p.per_recipient.iter().map(|e| estimate_json(e, &r)).collect::<Vec<_>>(),
    }))
}

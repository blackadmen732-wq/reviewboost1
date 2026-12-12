//! Names a provider or a list hands over (`frontend/lib/server/integrations/normalize.ts`).

use reviewboost_js as js;

/// `MAX_NAME_LENGTH`, in code points.
pub const MAX_NAME_LENGTH: usize = 120;

/// Port of `cleanName`: controls become spaces, whitespace collapses, at most 120 code points.
/// `None` when nothing printable is left.
pub fn clean_name(raw: &str) -> Option<String> {
    let replaced: String = raw
        .chars()
        .map(|c| if js::is_control(c) { ' ' } else { c })
        .collect();
    let collapsed = js::collapse_spaces(&replaced);
    let cleaned = js::trim(&collapsed);
    if cleaned.is_empty() {
        return None;
    }
    Some(js::first_code_points(cleaned, MAX_NAME_LENGTH).to_string())
}

/// Port of `displayHint`: "Ana R. · •••• 0101", at most 80 UTF-16 units. The result is UTF-16
/// because that cut, like JavaScript's, can fall inside an emoji and leave half of it.
pub fn display_hint(name: Option<&str>, phone: Option<&str>) -> Option<Vec<u16>> {
    let mut parts: Vec<String> = Vec::with_capacity(2);
    if let Some(cleaned) = name.and_then(clean_name) {
        let mut words = cleaned.split(' ');
        let first = words.next().unwrap_or("");
        match words.next_back() {
            Some(last) if !last.is_empty() => {
                let initial = last.chars().next().map(String::from).unwrap_or_default();
                parts.push(format!("{first} {initial}."));
            }
            _ => parts.push(first.to_string()),
        }
    }
    let digits: String = phone
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_digit)
        .collect();
    if digits.len() >= 2 {
        let keep = 4.min(digits.len() - 1);
        parts.push(format!("•••• {}", &digits[digits.len() - keep..]));
    }
    if parts.is_empty() {
        None
    } else {
        Some(js::utf16_prefix(&parts.join(" · "), 80))
    }
}

//! The sender line of a Text Request, ported from `frontend/lib/sms/text-request-templates.ts`.

use reviewboost_js as js;

/// `SENDER_NAME_MAX`.
pub const SENDER_NAME_MAX: usize = 30;

/// Port of `senderName`: controls become spaces, whitespace collapses, at most 30 code points.
pub fn sender_name(business_name: &str) -> String {
    let replaced: String = business_name
        .chars()
        .map(|c| if js::is_control(c) { ' ' } else { c })
        .collect();
    let collapsed = js::collapse_spaces(&replaced);
    let cleaned = js::trim(&collapsed);
    js::trim(js::first_code_points(cleaned, SENDER_NAME_MAX)).to_string()
}

/// Port of `consentAttestationText`.
pub fn consent_attestation_text(business_name: &str) -> String {
    let sender = sender_name(business_name);
    let who = if sender.is_empty() {
        "this business"
    } else {
        sender.as_str()
    };
    format!("I confirm this customer agreed to receive a text from {who} asking about their visit.")
}

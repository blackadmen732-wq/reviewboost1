//! The Rust port of the pure text rules in `lib/sms/text-request-templates.ts`.
//!
//! The rules live in `rust/crates`. `renderTextRequest` stays in TypeScript: it picks
//! a template by a key whose type the bridge cannot see, and it is one string replacement.

#![forbid(unsafe_code)]

/// Port of `senderName` (`lib/sms/text-request-templates.ts:44`).
pub fn sender_name(business_name: String) -> Result<String, String> {
    Ok(reviewboost_sender::sender_name(&business_name))
}

/// Port of `consentAttestationText` (`lib/sms/text-request-templates.ts:90`).
pub fn consent_attestation_text(business_name: String) -> Result<String, String> {
    Ok(reviewboost_sender::consent_attestation_text(&business_name))
}

//! JS bindings for `lib/sms/text-request-templates.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// rusty_alloc: faster than the system allocator per call, and batches on all cores do
/// not serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;

pub mod utf16;

/// `senderName`.
fn sender_name_inner(business_name: String) -> Result<String, String> {
    let out = port::sender_name(business_name)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "senderName")]
pub fn sender_name(business_name: String) -> Result<String, JsError> {
    crate::sender_name_inner(business_name).map_err(|e| JsError::new(&e))
}

/// `consentAttestationText`.
fn consent_attestation_text_inner(business_name: String) -> Result<String, String> {
    let out = port::consent_attestation_text(business_name)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "consentAttestationText")]
pub fn consent_attestation_text(business_name: String) -> Result<String, JsError> {
    crate::consent_attestation_text_inner(business_name).map_err(|e| JsError::new(&e))
}

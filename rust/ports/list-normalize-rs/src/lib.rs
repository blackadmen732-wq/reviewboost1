//! JS bindings for `lib/server/integrations/normalize.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// rusty_alloc: faster than the system allocator per call, and batches on all cores do
/// not serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;

pub mod utf16;

/// `cleanName`.
fn clean_name_inner(raw: Option<String>) -> Result<String, String> {
    let out = port::clean_name(raw)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "cleanName")]
pub fn clean_name(raw: Option<String>) -> Result<String, JsError> {
    crate::clean_name_inner(raw).map_err(|e| JsError::new(&e))
}

/// `providerPhoneE164`.
fn provider_phone_e164_inner(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<String, String> {
    let out = port::provider_phone_e164(raw, default_country_calling_code)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "providerPhoneE164")]
pub fn provider_phone_e164(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<String, JsError> {
    crate::provider_phone_e164_inner(raw, default_country_calling_code)
        .map_err(|e| JsError::new(&e))
}

/// `listPhoneE164`.
fn list_phone_e164_inner(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<String, String> {
    let out = port::list_phone_e164(raw, default_country_calling_code)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "listPhoneE164")]
pub fn list_phone_e164(
    raw: Option<String>,
    default_country_calling_code: Option<String>,
) -> Result<String, JsError> {
    crate::list_phone_e164_inner(raw, default_country_calling_code).map_err(|e| JsError::new(&e))
}

/// `displayHint`.
fn display_hint_inner(name: Option<String>, phone: Option<String>) -> Result<String, String> {
    let out = port::display_hint(name, phone)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "displayHint")]
pub fn display_hint(name: Option<String>, phone: Option<String>) -> Result<String, JsError> {
    crate::display_hint_inner(name, phone).map_err(|e| JsError::new(&e))
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE_IN: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static WIRE_OUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// This module's memory, where `index.cjs` reads and writes the wire buffers.
#[wasm_bindgen(js_name = "rustAnythingWireMemory")]
pub fn rust_anything_wire_memory() -> JsValue {
    wasm_bindgen::memory()
}

/// The address of an argument buffer of `len` bytes.
#[wasm_bindgen(js_name = "rustAnythingWireIn")]
pub fn rust_anything_wire_in(len: u32) -> u32 {
    WIRE_IN.with(|b| {
        let mut b = b.borrow_mut();
        b.resize(len as usize, 0);
        b.as_mut_ptr() as usize as u32
    })
}

/// The address of the last result.
#[wasm_bindgen(js_name = "rustAnythingWireOut")]
pub fn rust_anything_wire_out() -> u32 {
    WIRE_OUT.with(|b| b.borrow().as_ptr() as usize as u32)
}

/// Reads `len` argument bytes, runs `f`, and keeps its result for `rustAnythingWireOut`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> Result<u32, JsError> {
    let input = WIRE_IN.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut w = wire::Writer::default();
    let result = f(
        &mut wire::Reader::new(&input[..(len as usize).min(input.len())]),
        &mut w,
    );
    WIRE_IN.with(|b| *b.borrow_mut() = input);
    match result {
        // A result of another shape than the TS type: JS runs the call through JSON.
        Err(e) if e.starts_with(wire::MISMATCH) => return Ok(u32::MAX),
        other => other.map_err(|e| JsError::new(&e))?,
    }
    let n = w.0.len();
    WIRE_OUT.with(|b| *b.borrow_mut() = w.0);
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

static S_CLEAN_NAME_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `cleanName` over the binary wire.
#[wasm_bindgen(js_name = "cleanNameWire")]
pub fn clean_name_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::clean_name(raw)?;
        wire::write_value(w, out, &S_CLEAN_NAME_OUT)?;
        Ok(())
    })
}

static S_PROVIDER_PHONE_E164_OUT: wire::Schema = wire::Schema::Dyn;

/// `providerPhoneE164` over the binary wire.
#[wasm_bindgen(js_name = "providerPhoneE164Wire")]
pub fn provider_phone_e164_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<String> = r.opt_js(|r| r.string16())?;
        let default_country_calling_code: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::provider_phone_e164(raw, default_country_calling_code)?;
        wire::write_value(w, out, &S_PROVIDER_PHONE_E164_OUT)?;
        Ok(())
    })
}

static S_LIST_PHONE_E164_OUT: wire::Schema = wire::Schema::Dyn;

/// `listPhoneE164` over the binary wire.
#[wasm_bindgen(js_name = "listPhoneE164Wire")]
pub fn list_phone_e164_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let raw: Option<String> = r.opt_js(|r| r.string16())?;
        let default_country_calling_code: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::list_phone_e164(raw, default_country_calling_code)?;
        wire::write_value(w, out, &S_LIST_PHONE_E164_OUT)?;
        Ok(())
    })
}

static S_DISPLAY_HINT_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `displayHint` over the binary wire.
#[wasm_bindgen(js_name = "displayHintWire")]
pub fn display_hint_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let name: Option<String> = r.opt_js(|r| r.string16())?;
        let phone: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::display_hint(name, phone)?;
        wire::write_value(w, out, &S_DISPLAY_HINT_OUT)?;
        Ok(())
    })
}

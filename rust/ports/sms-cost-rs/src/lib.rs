//! JS bindings for `lib/server/sms/cost.ts`: generated from the signatures in `port.rs` by rust-anything.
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

/// `estimateMessageCost`.
fn estimate_message_cost_inner(text: String, rate: String) -> Result<String, String> {
    let rate = crate::js::from_json(&rate)?;
    let out = port::estimate_message_cost(text, rate)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "estimateMessageCost")]
pub fn estimate_message_cost(text: String, rate: String) -> Result<String, JsError> {
    crate::estimate_message_cost_inner(text, rate).map_err(|e| JsError::new(&e))
}

/// `previewCost`.
fn preview_cost_inner(bodies: Vec<String>, rate: String) -> Result<String, String> {
    let rate = crate::js::from_json(&rate)?;
    let out = port::preview_cost(bodies, rate)?;
    crate::js::to_json(&out)
}

#[wasm_bindgen(js_name = "previewCost")]
pub fn preview_cost(bodies: Vec<String>, rate: String) -> Result<String, JsError> {
    crate::preview_cost_inner(bodies, rate).map_err(|e| JsError::new(&e))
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

static S_ESTIMATE_MESSAGE_COST_1: wire::Schema = wire::Schema::Dyn;
static S_ESTIMATE_MESSAGE_COST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("encoding", wire::Schema::Str16),
    ("unitCount", wire::Schema::Num),
    ("segments", wire::Schema::Num),
    ("perSegmentMicros", wire::Schema::Num),
    ("totalMicros", wire::Schema::Num),
    ("currency", wire::Schema::Str16),
]);

/// `estimateMessageCost` over the binary wire.
#[wasm_bindgen(js_name = "estimateMessageCostWire")]
pub fn estimate_message_cost_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let text: String = r.string16()?;
        let rate: serde_json::Value = wire::read_value(r, &S_ESTIMATE_MESSAGE_COST_1)?;
        let out = &port::estimate_message_cost(text, rate)?;
        wire::write_value(w, out, &S_ESTIMATE_MESSAGE_COST_OUT)?;
        Ok(())
    })
}

static S_PREVIEW_COST_1: wire::Schema = wire::Schema::Dyn;
static S_PREVIEW_COST_OUT: wire::Schema = wire::Schema::Obj(&[
    ("recipients", wire::Schema::Num),
    ("totalSegments", wire::Schema::Num),
    ("totalMicros", wire::Schema::Num),
    ("currency", wire::Schema::Str16),
    (
        "perRecipient",
        wire::Schema::List(&wire::Schema::Obj(&[
            ("encoding", wire::Schema::Str16),
            ("unitCount", wire::Schema::Num),
            ("segments", wire::Schema::Num),
            ("perSegmentMicros", wire::Schema::Num),
            ("totalMicros", wire::Schema::Num),
            ("currency", wire::Schema::Str16),
        ])),
    ),
]);

/// `previewCost` over the binary wire.
#[wasm_bindgen(js_name = "previewCostWire")]
pub fn preview_cost_wire(len: u32) -> Result<u32, JsError> {
    wire_io(len, |r, w| {
        let bodies: Vec<String> = r.list(|r| r.string16())?;
        let rate: serde_json::Value = wire::read_value(r, &S_PREVIEW_COST_1)?;
        let out = &port::preview_cost(bodies, rate)?;
        wire::write_value(w, out, &S_PREVIEW_COST_OUT)?;
        Ok(())
    })
}

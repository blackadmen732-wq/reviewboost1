//! The WebAssembly module the Review Boost server loads.
//!
//! A thin layer over `reviewboost-core`: every rule lives there and is checked against the
//! TypeScript it replaces. This layer only chooses how answers cross into JavaScript, and it
//! crosses as little as it can: answers come back as flat numbers, and a cost preview is one
//! call for every recipient. `frontend/lib/server/rust/core.ts` turns them into the exact
//! objects the TypeScript returns.
//!
//! Only rules that measured faster than the TypeScript with the crossing included are
//! exported (see `rust/README.md`). The phone, name, list and CSV rules are ported and
//! verified in `reviewboost-core` too, but one call each costs more to cross than they take
//! to run, so the app keeps running those in TypeScript.
//!
//! Strings arrive as UTF-8, so a string with a lone surrogate would arrive changed. The
//! TypeScript side never sends one: it keeps those inputs in TypeScript.

// wasm-bindgen hands arguments over owned; taking them by value is how it works.
#![allow(clippy::needless_pass_by_value)]

use reviewboost_core::{cost, segments};
use wasm_bindgen::prelude::*;

/// `computeSegments` as `[encoding (0 gsm7, 1 ucs2), unitCount, segments,
/// remainingInLastSegment, perSegment]`.
#[wasm_bindgen]
pub fn segments(text: &str) -> Vec<u32> {
    let s = segments::compute_segments(text);
    vec![
        u32::from(s.encoding == segments::Encoding::Ucs2),
        s.unit_count,
        s.segments,
        s.remaining_in_last_segment,
        s.per_segment,
    ]
}

fn cost_code(e: cost::CostError) -> f64 {
    match e {
        cost::CostError::InvalidRate => 1.0,
        cost::CostError::InvalidCurrency => 2.0,
        cost::CostError::Overflow => 3.0,
    }
}

/// The message for a cost error code from [`cost_preview`].
#[wasm_bindgen]
pub fn cost_error_message(code: u32) -> String {
    match code {
        1 => cost::CostError::InvalidRate,
        2 => cost::CostError::InvalidCurrency,
        _ => cost::CostError::Overflow,
    }
    .message()
    .to_string()
}

/// `previewCost` for every body in one call: `[0, totalSegments, totalMicros]` followed by
/// `[encoding, unitCount, segments, totalMicros]` per body, or `[code]` when it throws.
/// `-0` survives, as it does in the TypeScript.
#[wasm_bindgen]
pub fn cost_preview(bodies: Vec<String>, per_segment_micros: f64, currency: &str) -> Vec<f64> {
    match cost::preview_cost(&bodies, per_segment_micros, currency) {
        Err(e) => vec![cost_code(e)],
        Ok(p) => {
            let mut out = Vec::with_capacity(3 + 4 * p.per_recipient.len());
            out.extend([0.0, p.total_segments, p.total_micros]);
            for e in &p.per_recipient {
                out.extend([
                    f64::from(u8::from(e.info.encoding == segments::Encoding::Ucs2)),
                    f64::from(e.info.unit_count),
                    f64::from(e.info.segments),
                    e.total_micros,
                ]);
            }
            out
        }
    }
}

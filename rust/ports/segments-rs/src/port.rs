//! The Rust port of `lib/server/sms/segments.ts`.
//!
//! The rule lives in `rust/crates`; this adapter only shapes its answer the way the
//! TypeScript returns it, so `rust-anything diff` and `gate` check the shared library itself.

#![forbid(unsafe_code)]

/// The `SegmentInfo` object `computeSegments` returns.
pub fn segment_info_json(info: &reviewboost_segments::SegmentInfo) -> serde_json::Value {
    serde_json::json!({
        "encoding": info.encoding.as_str(),
        "unitCount": info.unit_count,
        "segments": info.segments,
        "remainingInLastSegment": info.remaining_in_last_segment,
        "perSegment": info.per_segment,
    })
}

/// Port of `computeSegments` (`lib/server/sms/segments.ts:98`).
pub fn compute_segments(text: String) -> Result<serde_json::Value, String> {
    Ok(segment_info_json(&reviewboost_segments::compute_segments(
        &text,
    )))
}

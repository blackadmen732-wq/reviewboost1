//! The Rust port of `lib/csv/parse.ts`.
//!
//! The reader lives in `rust/crates`; this adapter only shapes its answer.

#![forbid(unsafe_code)]

/// Port of `detectDelimiter` (`lib/csv/parse.ts:14`).
pub fn detect_delimiter(text: String) -> Result<String, String> {
    Ok(reviewboost_csv::detect_delimiter(&text).to_string())
}

/// Port of `parseCsv` (`lib/csv/parse.ts:35`).
pub fn parse_csv(input: String) -> Result<Vec<serde_json::Value>, String> {
    Ok(reviewboost_csv::parse_csv(&input)
        .into_iter()
        .map(serde_json::Value::from)
        .collect())
}

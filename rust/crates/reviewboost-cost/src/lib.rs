//! SMS cost arithmetic, ported from `frontend/lib/server/sms/cost.ts`.
//!
//! Money is integer micro-units held in `f64`, because that is the JavaScript number the
//! TypeScript computes with: every product and sum is proven to stay a safe integer.

use reviewboost_js as js;
use reviewboost_segments::{SegmentInfo, compute_segments};

/// Why a cost could not be computed. The messages are the TypeScript ones, word for word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostError {
    /// The rate is negative, fractional, too large or not a number.
    InvalidRate,
    /// The currency is not three uppercase ASCII letters.
    InvalidCurrency,
    /// A product or sum left the range JavaScript numbers hold exactly.
    Overflow,
}

impl CostError {
    /// The error message the TypeScript module throws.
    pub const fn message(self) -> &'static str {
        match self {
            Self::InvalidRate => "perSegmentMicros must be a non-negative safe integer.",
            Self::InvalidCurrency => "currency must be an uppercase ISO-4217 code.",
            Self::Overflow => "SMS cost exceeds the safe integer range (micro-units).",
        }
    }
}

impl core::fmt::Display for CostError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for CostError {}

/// `assertRate`. The rate is an `f64` because that is what JavaScript hands over: the checks
/// (safe integer, not negative, `-0` allowed) are about exactly that value.
pub fn check_rate(per_segment_micros: f64, currency: &str) -> Result<(), CostError> {
    if !js::is_safe_integer(per_segment_micros) || per_segment_micros < 0.0 {
        return Err(CostError::InvalidRate);
    }
    if !is_currency_code(currency) {
        return Err(CostError::InvalidCurrency);
    }
    Ok(())
}

/// `/^[A-Z]{3}$/`.
pub fn is_currency_code(s: &str) -> bool {
    s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase())
}

fn safe(n: f64) -> Result<f64, CostError> {
    if js::is_safe_integer(n) {
        Ok(n)
    } else {
        Err(CostError::Overflow)
    }
}

/// The cost of one message body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageCost {
    /// Segment breakdown of the body.
    pub info: SegmentInfo,
    /// The rate, as given.
    pub per_segment_micros: f64,
    /// `segments × rate`, in micro-units.
    pub total_micros: f64,
}

/// Port of `estimateMessageCost`, after the rate was checked by the caller or by
/// [`estimate_message_cost`].
fn estimate_checked(text: &str, per_segment_micros: f64) -> Result<MessageCost, CostError> {
    let info = compute_segments(text);
    Ok(MessageCost {
        info,
        per_segment_micros,
        total_micros: safe(f64::from(info.segments) * per_segment_micros)?,
    })
}

/// Port of `estimateMessageCost`.
pub fn estimate_message_cost(
    text: &str,
    per_segment_micros: f64,
    currency: &str,
) -> Result<MessageCost, CostError> {
    check_rate(per_segment_micros, currency)?;
    estimate_checked(text, per_segment_micros)
}

/// A preview across recipients.
#[derive(Clone, Debug, PartialEq)]
pub struct CostPreview {
    /// One estimate per body, in order.
    pub per_recipient: Vec<MessageCost>,
    /// Sum of segments.
    pub total_segments: f64,
    /// Sum of costs, in micro-units.
    pub total_micros: f64,
}

/// Port of `previewCost`. Errors come in the order the TypeScript throws them: the rate, then
/// any one message, then the segment total, then the cost total.
pub fn preview_cost<S: AsRef<str>>(
    bodies: &[S],
    per_segment_micros: f64,
    currency: &str,
) -> Result<CostPreview, CostError> {
    check_rate(per_segment_micros, currency)?;
    let per_recipient = bodies
        .iter()
        .map(|b| estimate_checked(b.as_ref(), per_segment_micros))
        .collect::<Result<Vec<_>, _>>()?;
    // `reduce((s, e) => safeAdd(s, e.x), 0)`: the start is +0, so a sum of -0 terms is +0.
    let mut total_segments = 0.0;
    for e in &per_recipient {
        total_segments = safe(total_segments + f64::from(e.info.segments))?;
    }
    let mut total_micros = 0.0;
    for e in &per_recipient {
        total_micros = safe(total_micros + e.total_micros)?;
    }
    Ok(CostPreview {
        per_recipient,
        total_segments,
        total_micros,
    })
}

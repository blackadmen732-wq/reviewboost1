//! SMS segment counting, ported from `frontend/lib/server/sms/segments.ts` (GSM 03.38 and UCS-2).
//!
//! One non-GSM character switches the whole message to UCS-2 (70/67 units), seven extension
//! characters cost two septets, and a multi-unit character never straddles two segments.

/// The two encodings an SMS can use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// GSM 03.38 seven-bit alphabet.
    Gsm7,
    /// UCS-2, counted in UTF-16 code units.
    Ucs2,
}

impl Encoding {
    /// The name the TypeScript code uses.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gsm7 => "gsm7",
            Self::Ucs2 => "ucs2",
        }
    }

    /// `[single-message max, per-segment max when concatenated]`.
    const fn limits(self) -> (u32, u32) {
        match self {
            Self::Gsm7 => (160, 153),
            Self::Ucs2 => (70, 67),
        }
    }
}

/// How a message body splits into SMS segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentInfo {
    /// The encoding the whole message needs.
    pub encoding: Encoding,
    /// Encoded units: GSM-7 septets, or UTF-16 code units for UCS-2.
    pub unit_count: u32,
    /// Segments the message is sent as.
    pub segments: u32,
    /// Units still free in the final segment.
    pub remaining_in_last_segment: u32,
    /// The single or concatenated limit that applied.
    pub per_segment: u32,
}

/// GSM 03.38 basic character set: one septet each.
const fn is_gsm7_basic(c: char) -> bool {
    matches!(
        c,
        '@' | '£' | '$' | '¥' | 'è' | 'é' | 'ù' | 'ì' | 'ò' | 'Ç' | '\n' | 'Ø' | 'ø' | '\r'
            | 'Å' | 'å' | 'Δ' | '_' | 'Φ' | 'Γ' | 'Λ' | 'Ω' | 'Π' | 'Ψ' | 'Σ' | 'Θ' | 'Ξ'
            | 'Æ' | 'æ' | 'ß' | 'É' | ' ' | '!' | '"' | '#' | '¤' | '%' | '&' | '\''
            | '(' | ')' | '*' | '+' | ',' | '-' | '.' | '/' | '0'..='9' | ':' | ';' | '<'
            | '=' | '>' | '?' | '¡' | 'A'..='Z' | 'Ä' | 'Ö' | 'Ñ' | 'Ü' | '§' | '¿'
            | 'a'..='z' | 'ä' | 'ö' | 'ñ' | 'ü' | 'à'
    )
}

/// GSM 03.38 extension table: an escape plus the character, two septets each.
const fn is_gsm7_extension(c: char) -> bool {
    matches!(
        c,
        '\u{0C}' | '^' | '{' | '}' | '\\' | '[' | '~' | ']' | '|' | '€'
    )
}

/// Port of `computeSegments`. A multi-unit character never straddles two segments.
pub fn compute_segments(text: &str) -> SegmentInfo {
    let encoding = if text
        .chars()
        .all(|c| is_gsm7_basic(c) || is_gsm7_extension(c))
    {
        Encoding::Gsm7
    } else {
        Encoding::Ucs2
    };
    let cost = |c: char| -> u32 {
        match encoding {
            Encoding::Gsm7 => {
                if is_gsm7_extension(c) {
                    2
                } else {
                    1
                }
            }
            // `ch.length >= 2`: a code point outside the BMP is a surrogate pair.
            Encoding::Ucs2 => {
                if c.len_utf16() >= 2 {
                    2
                } else {
                    1
                }
            }
        }
    };
    let (single, concat) = encoding.limits();
    let unit_count: u32 = text.chars().map(cost).sum();

    if unit_count == 0 {
        return SegmentInfo {
            encoding,
            unit_count: 0,
            segments: 1,
            remaining_in_last_segment: single,
            per_segment: single,
        };
    }
    if unit_count <= single {
        return SegmentInfo {
            encoding,
            unit_count,
            segments: 1,
            remaining_in_last_segment: single - unit_count,
            per_segment: single,
        };
    }

    let mut segments = 1;
    let mut used = 0;
    for c in text.chars() {
        let cost = cost(c);
        if used + cost > concat {
            segments += 1;
            used = cost;
        } else {
            used += cost;
        }
    }
    SegmentInfo {
        encoding,
        unit_count,
        segments,
        remaining_in_last_segment: concat - used,
        per_segment: concat,
    }
}

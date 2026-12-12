//! The JavaScript string rules Review Boost's Rust ports depend on, written down once:
//! what `\s`, `trim()` and `\p{Cc}` mean, code points against UTF-16 units, and safe integers.

/// `\s` in a JavaScript regular expression, and what `String.prototype.trim` removes: ECMAScript
/// `WhiteSpace` plus `LineTerminator`. Unlike Rust's `char::is_whitespace` it includes U+FEFF and
/// excludes U+0085.
pub const fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// `String.prototype.trim`.
pub fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `\p{Cc}`: C0 controls, DEL and C1 controls.
pub const fn is_control(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
}

/// `s.replace(/\s+/g, " ")`.
pub fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_space = false;
    for c in s.chars() {
        if is_space(c) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// `Array.from(s).slice(0, n).join("")`: the first `n` code points.
pub fn first_code_points(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

/// `s.slice(0, n)` in UTF-16 code units. A cut through a surrogate pair keeps the lone high
/// surrogate, as JavaScript does, which is why the result is code units and not a `String`.
pub fn utf16_prefix(s: &str, n: usize) -> Vec<u16> {
    s.encode_utf16().take(n).collect()
}

/// Whether `n` is a JavaScript safe integer (`Number.isSafeInteger`).
pub fn is_safe_integer(n: f64) -> bool {
    const MAX_SAFE: f64 = 9_007_199_254_740_991.0; // recorded-literal: Number.MAX_SAFE_INTEGER
    #[allow(clippy::float_cmp)] // exact by intent: this is `Number.isInteger`
    let integral = n.trunc() == n;
    n.is_finite() && integral && n.abs() <= MAX_SAFE
}

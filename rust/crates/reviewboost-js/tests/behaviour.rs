//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_js::*;

#[test]
fn space_matches_javascript() {
    assert!(is_space('\u{FEFF}'));
    assert!(!is_space('\u{85}'));
    assert!(!is_space('\u{200B}'));
    assert_eq!(trim("\u{FEFF} a \u{3000}"), "a");
    assert_eq!(collapse_spaces("a \t\n b"), "a b");
}

#[test]
fn prefixes() {
    assert_eq!(first_code_points("a😀b", 2), "a😀");
    assert_eq!(first_code_points("ab", 5), "ab");
    assert_eq!(utf16_prefix("a😀", 2), vec![0x61, 0xD83D]);
}

#[test]
fn safe_integers() {
    assert!(is_safe_integer(0.0));
    assert!(is_safe_integer(-0.0));
    assert!(is_safe_integer(9_007_199_254_740_991.0));
    assert!(!is_safe_integer(9_007_199_254_740_992.0));
    assert!(!is_safe_integer(1.5));
    assert!(!is_safe_integer(f64::NAN));
    assert!(!is_safe_integer(f64::INFINITY));
}

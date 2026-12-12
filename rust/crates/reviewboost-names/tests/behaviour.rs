//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_names::*;

fn hint(name: Option<&str>, phone: Option<&str>) -> Option<String> {
    display_hint(name, phone).map(|u| String::from_utf16(&u).unwrap())
}

#[test]
fn names() {
    assert_eq!(
        clean_name("  Ana\u{0}\u{85} Ruiz  ").as_deref(),
        Some("Ana Ruiz")
    );
    assert_eq!(clean_name("\u{FEFF}\u{7F}"), None);
    assert_eq!(clean_name(&"é".repeat(200)).unwrap().chars().count(), 120);
}

#[test]
fn hints() {
    assert_eq!(
        hint(Some("Ana Maria Ruiz"), Some("+1 555 010 0101")).as_deref(),
        Some("Ana R. · •••• 0101")
    );
    assert_eq!(hint(Some("Ana"), None).as_deref(), Some("Ana"));
    assert_eq!(hint(None, Some("12")).as_deref(), Some("•••• 2"));
    assert_eq!(hint(None, Some("1")), None);
    assert_eq!(hint(Some("Ana 😀x"), None).as_deref(), Some("Ana 😀."));
}

#[test]
fn hint_cut_can_split_an_emoji() {
    let units = display_hint(Some(&format!("{}😀", "a".repeat(79))), None).unwrap();
    assert_eq!(units.len(), 80);
    assert_eq!(units[79], 0xD83D);
}

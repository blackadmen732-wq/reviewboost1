//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_sender::*;

#[test]
fn sender_line() {
    assert_eq!(sender_name("  Joe's\u{0}\nCafé \u{3000} "), "Joe's Café");
    assert_eq!(sender_name(&"😀".repeat(40)).chars().count(), 30);
    assert_eq!(
        sender_name(&format!("{}  b", "a".repeat(29))),
        "a".repeat(29)
    );
    assert_eq!(
        consent_attestation_text("\u{1}\u{2}"),
        "I confirm this customer agreed to receive a text from this business asking about their visit."
    );
}

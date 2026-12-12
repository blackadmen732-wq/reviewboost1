//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_segments::*;

#[test]
fn empty_message_is_one_segment() {
    let s = compute_segments("");
    assert_eq!(
        (
            s.encoding,
            s.unit_count,
            s.segments,
            s.remaining_in_last_segment
        ),
        (Encoding::Gsm7, 0, 1, 160)
    );
}

#[test]
fn gsm7_limits() {
    assert_eq!(compute_segments(&"a".repeat(160)).segments, 1);
    let s = compute_segments(&"a".repeat(161));
    assert_eq!(
        (s.segments, s.per_segment, s.remaining_in_last_segment),
        (2, 153, 145)
    );
}

#[test]
fn extension_characters_count_twice_and_never_split() {
    let s = compute_segments("€");
    assert_eq!(s.unit_count, 2);
    // 152 plain + one 2-unit char: the € cannot fit in the first 153, so it starts segment 2.
    let s = compute_segments(&format!("{}€{}", "a".repeat(152), "a".repeat(10)));
    assert_eq!((s.segments, s.remaining_in_last_segment), (2, 153 - 12));
}

#[test]
fn one_emoji_switches_to_ucs2() {
    let s = compute_segments(&format!("{}😀", "a".repeat(68)));
    assert_eq!(
        (s.encoding, s.unit_count, s.segments),
        (Encoding::Ucs2, 70, 1)
    );
    let s = compute_segments(&format!("{}😀", "a".repeat(66)));
    assert_eq!((s.unit_count, s.segments), (68, 1));
    let s = compute_segments(&format!("{}😀a", "a".repeat(68)));
    assert_eq!(
        (s.unit_count, s.segments, s.remaining_in_last_segment),
        (71, 2, 67 - 4)
    );
}

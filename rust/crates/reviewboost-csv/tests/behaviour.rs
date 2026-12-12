//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_csv::*;

#[test]
fn delimiters() {
    assert_eq!(
        detect_delimiter("Client list 2026\nname;phone;email\n"),
        ';'
    );
    assert_eq!(detect_delimiter("a\tb\tc\n"), '\t');
    assert_eq!(detect_delimiter("\"a;b\",c\n"), ',');
    assert_eq!(detect_delimiter(""), ',');
}

#[test]
fn quoted_fields() {
    let rows =
        parse_csv("\u{FEFF}name,note\r\n\"Ruiz, Ana\", \"said \"\"hi\"\"\nthen left\"\n=1+1,x");
    assert_eq!(
        rows,
        vec![
            vec!["name".to_string(), "note".into()],
            vec!["Ruiz, Ana".into(), "said \"hi\"\nthen left".into()],
            vec!["=1+1".into(), "x".into()],
        ]
    );
}

#[test]
fn limits() {
    let wide = (0..40).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    assert_eq!(parse_csv(&wide)[0].len(), MAX_CSV_COLUMNS);
    let tall = "a\n".repeat(3000);
    assert_eq!(parse_csv(&tall).len(), MAX_CSV_ROWS);
    assert_eq!(
        parse_csv("a,\n"),
        vec![vec!["a".to_string(), String::new()]]
    );
    assert!(parse_csv("").is_empty());
}

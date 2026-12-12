//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_cost::*;

#[test]
fn cost_checks_and_totals() {
    assert_eq!(
        estimate_message_cost("hi", -1.0, "USD"),
        Err(CostError::InvalidRate)
    );
    assert_eq!(
        estimate_message_cost("hi", 1.5, "USD"),
        Err(CostError::InvalidRate)
    );
    assert_eq!(
        estimate_message_cost("hi", 1.0, "usd"),
        Err(CostError::InvalidCurrency)
    );
    assert_eq!(
        estimate_message_cost("hi", 1.0, "ÜSD"),
        Err(CostError::InvalidCurrency)
    );
    let c = estimate_message_cost(&"a".repeat(161), 7_500.0, "USD").unwrap();
    assert!((c.total_micros - 15_000.0).abs() < f64::EPSILON);
    assert_eq!(
        estimate_message_cost(&"a".repeat(161), 9_007_199_254_740_991.0, "USD"),
        Err(CostError::Overflow)
    );
    let p = preview_cost(&["a", "b"], 5_000_000_000_000_000.0, "USD");
    assert_eq!(p, Err(CostError::Overflow));
    let p = preview_cost::<&str>(&[], 5.0, "EUR").unwrap();
    assert!(p.total_micros == 0.0 && p.total_micros.is_sign_positive());
}

#[test]
fn negative_zero_rate_is_allowed() {
    let c = estimate_message_cost("hi", -0.0, "USD").unwrap();
    assert!(c.total_micros == 0.0 && c.total_micros.is_sign_negative());
    let p = preview_cost(&["hi"], -0.0, "USD").unwrap();
    assert!(p.total_micros.is_sign_positive());
}

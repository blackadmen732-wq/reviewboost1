//! Behaviour checks; the recorded TypeScript calls are replayed in `rust/ports`.

use reviewboost_phone::*;

#[test]
fn strict_e164() {
    assert_eq!(
        normalize_phone(" +1 (555) 123-4567 ", None).unwrap().e164,
        "+15551234567"
    );
    assert_eq!(
        normalize_phone("0044 20 7946 0958", None)
            .unwrap()
            .last_four,
        "0958"
    );
    assert_eq!(
        normalize_phone("5551234567", None),
        Err(PhoneError::NotInternational)
    );
    assert_eq!(
        normalize_phone("07946 0958 12", Some("+44")).unwrap().e164,
        "+447946095812"
    );
    assert_eq!(
        normalize_phone("5551234567", Some("1234")),
        Err(PhoneError::InvalidCallingCode)
    );
    assert_eq!(
        normalize_phone("5551234567", Some("")),
        Err(PhoneError::NotInternational)
    );
    assert_eq!(
        normalize_phone("+0123456789", None),
        Err(PhoneError::NotE164)
    );
    assert_eq!(
        normalize_phone("+1555abc4567", None),
        Err(PhoneError::NotE164)
    );
    // Full-width digits are not \d.
    assert_eq!(
        normalize_phone("+１５５５１２３４５６７", None),
        Err(PhoneError::NotE164)
    );
}

#[test]
fn list_numbers_in_north_america() {
    let one = Some("1");
    assert_eq!(
        list_phone_e164(Some("(555) 223-4567"), one),
        PhoneE164::Ok("+15552234567".into())
    );
    assert_eq!(
        list_phone_e164(Some("1-555-223-4567"), one),
        PhoneE164::Ok("+15552234567".into())
    );
    assert_eq!(
        list_phone_e164(Some("1 555 123 4567"), one),
        PhoneE164::Invalid
    );
    assert_eq!(
        list_phone_e164(Some("+1 155 223 4567"), None),
        PhoneE164::Invalid
    );
    assert_eq!(
        list_phone_e164(Some("+44 20 7946 0958"), one),
        PhoneE164::Ok("+442079460958".into())
    );
    assert_eq!(list_phone_e164(Some("   "), one), PhoneE164::Missing);
    assert_eq!(list_phone_e164(None, one), PhoneE164::Missing);
    assert_eq!(
        list_phone_e164(Some("020 7946 0958"), Some("44")),
        PhoneE164::Ok("+442079460958".into())
    );
}

#[test]
fn provider_ignores_unusable_codes() {
    assert_eq!(
        provider_phone_e164(Some("5552234567"), Some("+1")),
        PhoneE164::Invalid
    );
    assert_eq!(
        provider_phone_e164(Some("5552234567"), Some("1")),
        PhoneE164::Ok("+15552234567".into())
    );
}

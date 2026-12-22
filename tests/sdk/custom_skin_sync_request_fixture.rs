#[path = "../../src/sdk/custom_skin_request.rs"]
mod custom_skin_request;

use custom_skin_request::CustomSkinSyncRequest;

fn valid_request() -> CustomSkinSyncRequest {
    CustomSkinSyncRequest {
        id: 638_000_000_000_000_000,
        name: "Local test skin".to_owned(),
        skin: "iVBORw0KGgo=".to_owned(),
    }
}

#[test]
fn accepts_a_well_formed_single_skin_request() {
    assert!(valid_request().validate().is_ok());
}

#[test]
fn rejects_non_positive_skin_ids() {
    let mut request = valid_request();
    request.id = 0;
    assert!(request.validate().is_err());
}

#[test]
fn rejects_empty_or_oversized_names() {
    let mut request = valid_request();
    request.name = "   ".to_owned();
    assert!(request.validate().is_err());

    request.name = "x".repeat(65);
    assert!(request.validate().is_err());
}

#[test]
fn rejects_non_base64_skin_payloads() {
    let mut request = valid_request();
    request.skin = "not base64!".to_owned();
    assert!(request.validate().is_err());
}

#[test]
fn rejects_nul_terminated_payloads() {
    let mut request = valid_request();
    request.name.push('\0');
    assert!(request.validate().is_err());

    request = valid_request();
    request.skin.push('\0');
    assert!(request.validate().is_err());
}

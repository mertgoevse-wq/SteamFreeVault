use sfv_core::universal_ids::*;

#[test]
fn test_store_id_serialization() {
    let steam = StoreId::Steam;
    let json = serde_json::to_string(&steam).unwrap();
    assert_eq!(json, "\"steam\"");
    let deserialized: StoreId = serde_json::from_str(&json).unwrap();
    assert_eq!(deserialized, StoreId::Steam);

    let epic = StoreId::Epic;
    assert_eq!(epic.to_string(), "epic");
}

#[test]
fn test_typed_identifiers() {
    let offer_id = OfferId::new("test-offer-123");
    assert_eq!(offer_id.as_str(), "test-offer-123");
    assert_eq!(offer_id.to_string(), "test-offer-123");
}

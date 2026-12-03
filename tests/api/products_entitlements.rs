// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"feature":{"code":"sample","id":"feature_id_53","name":"sample"},"value":{"type":"BOOLEAN","enabled":false}}]}"#,
    );
    client
        .products()
        .entitlements()
        .list("product_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v1/products/product_id/entitlements"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"RAISE_TO","feature_id":"feature_id_67","id":"entitlement_id_0","level":"FEATURE","updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"BOOLEAN","enabled":true}}]}"#,
    );
    client.products().entitlements().create("product_id", decode::<meteroid_rs::models::CreateEntitlementsRequest>(r#"{"entitlements":[{"feature_id":"feature_id_2","value":{"type":"BOOLEAN","enabled":true}}]}"#)).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v1/products/product_id/entitlements"]
    );
}

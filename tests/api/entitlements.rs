// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list_for_customer() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"attributes_ignored":["sample"],"entitlements":[{"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"feature":{"code":"sample","id":"feature_id_84"},"included_by":"customer","levels":[{"level":"resource_type","primary":true}],"name":"sample","type":"value"}],"etag":"sample","warnings":["sample"]}"#,
    );
    client
        .entitlements()
        .list_for_customer("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/entitlements"]
    );
}

#[tokio::test]
async fn check() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"allowed":false,"as_of":"2024-03-15T10:30:45.123+02:00","attributes_ignored":["sample"],"feature":{"code":"sample","id":"feature_id_95"},"in_overage":true,"levels":[{"allowed":true,"in_overage":true,"level":"customer","near_limit":false,"primary":false}],"near_limit":false,"usage_source":"live","warnings":["sample"]}"#,
    );
    client
        .entitlements()
        .check(
            "id_or_external_id",
            decode::<meteroid_rs::models::CheckEntitlement>(r#"{"feature":"sample"}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/entitlements/check"]
    );
}

#[tokio::test]
async fn retrieve_for_customer() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"feature":{"code":"sample","id":"feature_id_19"},"included_by":"customer","levels":[{"level":"resource_type","primary":false}],"name":"sample","type":"limit","warnings":["sample"]}"#,
    );
    client
        .entitlements()
        .retrieve_for_customer("id_or_external_id", "feature", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/entitlements/feature"]
    );
}

#[tokio::test]
async fn check_by_query() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"allowed":false,"as_of":"2024-03-15T10:30:45.123+02:00","attributes_ignored":["sample"],"feature":{"code":"sample","id":"feature_id_95"},"in_overage":true,"levels":[{"allowed":true,"in_overage":true,"level":"customer","near_limit":false,"primary":false}],"near_limit":false,"usage_source":"live","warnings":["sample"]}"#,
    );
    client
        .entitlements()
        .check_by_query("id_or_external_id", "feature", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/entitlements/feature/check"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"cap_at","feature":"sample","id":"entitlement_id_13","level":"customer","owner":{"id":"sample","type":"plan"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}"#,
    );
    client.entitlements().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/entitlements/id"]);
}

#[tokio::test]
async fn list_history() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"cap_at","feature":"sample","id":"entitlement_id_78","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .entitlements()
        .list_history("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/entitlements/id/history"]
    );
}

#[tokio::test]
async fn list_for_subscription() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"feature":{"code":"sample","id":"feature_id_41"},"level":"customer","name":"sample","type":"limit"}]}"#,
    );
    client
        .entitlements()
        .list_for_subscription("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id/entitlements"]
    );
}

#[tokio::test]
async fn retrieve_for_subscription() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"feature":{"code":"sample","id":"feature_id_41"},"level":"customer","name":"sample","type":"limit"}]}"#,
    );
    client
        .entitlements()
        .retrieve_for_subscription("id_or_external_id", "feature")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id/entitlements/feature"]
    );
}

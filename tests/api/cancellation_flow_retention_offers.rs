// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"archived_at":"2023-12-31T23:59:59.999-05:30","coupon":{"code":"sample","id":"coupon_id_41"},"created_at":"2024-03-15T10:30:45.123+02:00","description":"sample","id":"retention_offer_id_0","kind":"contact","offer":{"code":"sample","id":"offer_id_67","name":"sample"},"plan":{"code":"sample","id":"plan_id_12"},"title":"sample","unavailable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}]}"#,
    );
    client
        .cancellation_flow()
        .retention_offers()
        .list(None)
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/retention-offers"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","coupon":{"code":"sample","id":"coupon_id_19"},"created_at":"2024-03-15T10:30:45.123+02:00","description":"sample","id":"retention_offer_id_90","kind":"plan_change","offer":{"code":"sample","id":"offer_id_50","name":"sample"},"plan":{"code":"sample","id":"plan_id_5"},"title":"sample","unavailable":false,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_offers()
        .create(
            decode::<meteroid_rs::models::CreateRetentionOffer>(
                r#"{"kind":"catalog_offer","title":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/retention-offers"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","coupon":{"code":"sample","id":"coupon_id_19"},"created_at":"2024-03-15T10:30:45.123+02:00","description":"sample","id":"retention_offer_id_90","kind":"plan_change","offer":{"code":"sample","id":"offer_id_50","name":"sample"},"plan":{"code":"sample","id":"plan_id_5"},"title":"sample","unavailable":false,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_offers()
        .retrieve("id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/retention-offers/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","coupon":{"code":"sample","id":"coupon_id_19"},"created_at":"2024-03-15T10:30:45.123+02:00","description":"sample","id":"retention_offer_id_90","kind":"plan_change","offer":{"code":"sample","id":"offer_id_50","name":"sample"},"plan":{"code":"sample","id":"plan_id_5"},"title":"sample","unavailable":false,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_offers()
        .update(
            "id",
            decode::<meteroid_rs::models::UpdateRetentionOffer>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/retention-offers/id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","coupon":{"code":"sample","id":"coupon_id_19"},"created_at":"2024-03-15T10:30:45.123+02:00","description":"sample","id":"retention_offer_id_90","kind":"plan_change","offer":{"code":"sample","id":"offer_id_50","name":"sample"},"plan":{"code":"sample","id":"plan_id_5"},"title":"sample","unavailable":false,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_offers()
        .archive("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/retention-offers/id/archive"]
    );
}

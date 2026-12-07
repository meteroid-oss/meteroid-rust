// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"archived_at":"2023-12-31T23:59:59.999-05:30","created_at":"2024-03-15T10:30:45.123+02:00","id":"retention_reason_id_90","label":"sample","offer":"retention_offer_id_0","position":2147483647,"updated_at":"2023-12-31T23:59:59.999-05:30"}]}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .list(None)
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/retention-reasons"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2023-12-31T23:59:59.999-05:30","id":"retention_reason_id_44","label":"sample","offer":"retention_offer_id_90","position":-123456789,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .create(
            decode::<meteroid_rs::models::CreateRetentionReason>(r#"{"label":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/retention-reasons"]
    );
}

#[tokio::test]
async fn reorder() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"archived_at":"2023-12-31T23:59:59.999-05:30","created_at":"2024-03-15T10:30:45.123+02:00","id":"retention_reason_id_90","label":"sample","offer":"retention_offer_id_0","position":2147483647,"updated_at":"2023-12-31T23:59:59.999-05:30"}]}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .reorder(
            decode::<meteroid_rs::models::ReorderRetentionReasons>(r#"{"ids":["sample"]}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/retention-reasons/reorder"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2023-12-31T23:59:59.999-05:30","id":"retention_reason_id_44","label":"sample","offer":"retention_offer_id_90","position":-123456789,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .retrieve("id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/retention-reasons/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2023-12-31T23:59:59.999-05:30","id":"retention_reason_id_44","label":"sample","offer":"retention_offer_id_90","position":-123456789,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .update(
            "id",
            decode::<meteroid_rs::models::UpdateRetentionReason>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/retention-reasons/id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2023-12-31T23:59:59.999-05:30","id":"retention_reason_id_44","label":"sample","offer":"retention_offer_id_90","position":-123456789,"updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .cancellation_flow()
        .retention_reasons()
        .archive("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/retention-reasons/id/archive"]
    );
}

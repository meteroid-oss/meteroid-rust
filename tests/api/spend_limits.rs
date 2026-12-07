// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"action":"stop","amount":-9007199254740993,"archived":true,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_25","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":2147483647}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .spend_limits()
        .list("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/spend-limits"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"action":"stop","amount":9007199254740993,"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_40","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":-2147483648}"#,
    );
    client
        .spend_limits()
        .create(
            "id_or_external_id",
            decode::<meteroid_rs::models::CreateSpendLimit>(
                r#"{"amount":9007199254740993,"currency":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/spend-limits"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"action":"stop","amount":9007199254740993,"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_40","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":-2147483648}"#,
    );
    client
        .spend_limits()
        .retrieve("id_or_external_id", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/spend-limits/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"action":"stop","amount":9007199254740993,"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_40","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":-2147483648}"#,
    );
    client
        .spend_limits()
        .update(
            "id_or_external_id",
            "id",
            decode::<meteroid_rs::models::UpdateSpendLimit>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/customers/id_or_external_id/spend-limits/id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"action":"stop","amount":9007199254740993,"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_40","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":-2147483648}"#,
    );
    client
        .spend_limits()
        .archive("id_or_external_id", "id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/spend-limits/id/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"action":"stop","amount":9007199254740993,"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","id":"spend_limit_id_40","notify_customer":false,"set_by":"customer","status":"reached","threshold_percents":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","version":-2147483648}"#,
    );
    client
        .spend_limits()
        .unarchive("id_or_external_id", "id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/spend-limits/id/unarchive"]
    );
}

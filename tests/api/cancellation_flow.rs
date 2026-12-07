// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn accept_offer() {
    let (client, requests) = mock(200, Some("application/json"), r#"{}"#);
    client
        .cancellation_flow()
        .accept_offer("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/cancellation-sessions/id/accept"]
    );
}

#[tokio::test]
async fn confirm() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"effective_date":"1999-12-31"}"#,
    );
    client
        .cancellation_flow()
        .confirm("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/cancellation-sessions/id/confirm"]
    );
}

#[tokio::test]
async fn submit_reason() {
    let (client, requests) = mock(200, Some("application/json"), r#"{}"#);
    client
        .cancellation_flow()
        .submit_reason(
            "id",
            decode::<meteroid_rs::models::CancellationReasonInput>(r#"{"reason":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/cancellation-sessions/id/reason"]
    );
}

#[tokio::test]
async fn retrieve_settings() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"enabled":false,"offer_cooldown_days":123456789}"#,
    );
    client
        .cancellation_flow()
        .retrieve_settings()
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/retention-settings"]
    );
}

#[tokio::test]
async fn update_settings() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"enabled":false,"offer_cooldown_days":123456789}"#,
    );
    client
        .cancellation_flow()
        .update_settings(decode::<meteroid_rs::models::UpdateRetentionSettings>(
            r#"{}"#,
        ))
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/retention-settings"]
    );
}

#[tokio::test]
async fn start() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"enabled":false,"reasons":[{"id":"sample","label":"sample"}]}"#,
    );
    client
        .cancellation_flow()
        .start("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/subscriptions/id_or_external_id/cancellation-flow"]
    );
}

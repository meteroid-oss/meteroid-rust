// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn ingest() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"accepted":-9007199254740993,"rejected":[{"event_id":"sample","index":-9007199254740993,"message":"sample","path":"sample"}]}"#,
    );
    client
        .events()
        .ingest(
            decode::<meteroid_rs::models::IngestEvents>(
                r#"{"events":[{"code":"sample","customer":"sample","event_id":"sample"}]}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/events/ingest"]);
}

#[tokio::test]
async fn amend() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"ingested_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.events().amend("id", decode::<meteroid_rs::models::AmendEvent>(r#"{"customer":"sample","properties":{"alpha":"sample"},"timestamp":"2024-03-15T10:30:45.123+02:00"}"#), None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/events/id/amend"]);
}

#[tokio::test]
async fn void() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"ingested_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .events()
        .void(
            "id",
            decode::<meteroid_rs::models::VoidEvent>(r#"{"customer":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/events/id/void"]);
}

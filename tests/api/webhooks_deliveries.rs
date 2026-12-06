// this file is @generated
use crate::mock;

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"attempts":-2147483648,"created_at":"2023-12-31T23:59:59.999-05:30","endpoint":"webhook_endpoint_id_44","event":"event_id_47","event_type":"sample","id":"webhook_delivery_id_13","manual":true,"status":"in_flight"}"#,
    );
    client.webhooks().deliveries().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/deliveries/id"]
    );
}

#[tokio::test]
async fn resend() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"attempts":-2147483648,"created_at":"2023-12-31T23:59:59.999-05:30","endpoint":"webhook_endpoint_id_44","event":"event_id_47","event_type":"sample","id":"webhook_delivery_id_13","manual":true,"status":"in_flight"}"#,
    );
    client
        .webhooks()
        .deliveries()
        .resend("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/webhooks/deliveries/id/resend"]
    );
}

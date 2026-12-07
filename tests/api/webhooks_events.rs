// this file is @generated
use crate::mock;

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"type":"addon.archived","api_version":"sample","created_at":"2023-12-31T23:59:59.999-05:30","data":{"archived":false,"charge":{"product":"sample"},"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","entitlements":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"raise_to","feature":"sample","id":"entitlement_id_9","level":"resource_type","owner":{"id":"sample","type":"plan"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"id":"add_on_id_35","name":"sample","self_serviceable":false},"id":"event_id_90"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.webhooks().events().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/webhooks/events"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"type":"addon.archived","api_version":"sample","created_at":"2024-03-15T10:30:45.123+02:00","data":{"archived":true,"charge":{"product":"sample"},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","entitlements":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"raise_to","feature":"sample","id":"entitlement_id_12","level":"resource_type","owner":{"id":"sample","type":"feature"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"id":"add_on_id_73","name":"sample","self_serviceable":true},"id":"event_id_44"}"#,
    );
    client.webhooks().events().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/events/id"]
    );
}

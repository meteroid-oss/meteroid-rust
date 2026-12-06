// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"consecutive_failures":2147483647,"created_at":"2023-12-31T23:59:59.999-05:30","disabled":true,"event_types":["plan.published"],"headers":[{"name":"sample","sensitive":true,"set":true}],"id":"webhook_endpoint_id_39","max_in_flight":-2147483648,"needs_setup":false,"url":"sample"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.webhooks().endpoints().list(None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/endpoints"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"consecutive_failures":123456789,"created_at":"2023-12-31T23:59:59.999-05:30","disabled":false,"event_types":["wallet.auto_top_up_cap_reached"],"headers":[{"name":"sample","sensitive":false,"set":false}],"id":"webhook_endpoint_id_1","max_in_flight":-2147483648,"needs_setup":false,"url":"sample","secret":"sample"}"#,
    );
    client
        .webhooks()
        .endpoints()
        .create(
            decode::<meteroid_rs::models::CreateWebhookEndpoint>(r#"{"url":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/webhooks/endpoints"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"consecutive_failures":123456789,"created_at":"2023-12-31T23:59:59.999-05:30","disabled":false,"event_types":["wallet.auto_top_up_cap_reached"],"headers":[{"name":"sample","sensitive":false,"set":false}],"id":"webhook_endpoint_id_1","max_in_flight":-2147483648,"needs_setup":false,"url":"sample"}"#,
    );
    client.webhooks().endpoints().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/endpoints/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"consecutive_failures":123456789,"created_at":"2023-12-31T23:59:59.999-05:30","disabled":false,"event_types":["wallet.auto_top_up_cap_reached"],"headers":[{"name":"sample","sensitive":false,"set":false}],"id":"webhook_endpoint_id_1","max_in_flight":-2147483648,"needs_setup":false,"url":"sample"}"#,
    );
    client
        .webhooks()
        .endpoints()
        .update(
            "id",
            decode::<meteroid_rs::models::UpdateWebhookEndpoint>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/webhooks/endpoints/id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"consecutive_failures":123456789,"created_at":"2023-12-31T23:59:59.999-05:30","disabled":false,"event_types":["wallet.auto_top_up_cap_reached"],"headers":[{"name":"sample","sensitive":false,"set":false}],"id":"webhook_endpoint_id_1","max_in_flight":-2147483648,"needs_setup":false,"url":"sample"}"#,
    );
    client
        .webhooks()
        .endpoints()
        .archive("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/webhooks/endpoints/id/archive"]
    );
}

#[tokio::test]
async fn list_deliveries() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"attempts":-123456789,"created_at":"2024-03-15T10:30:45.123+02:00","endpoint":"webhook_endpoint_id_90","event":"event_id_67","event_type":"sample","id":"webhook_delivery_id_78","manual":false,"status":"succeeded"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .webhooks()
        .endpoints()
        .list_deliveries("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/endpoints/id/deliveries"]
    );
}

#[tokio::test]
async fn rotate_secret() {
    let (client, requests) = mock(200, Some("application/json"), r#"{"secret":"sample"}"#);
    client
        .webhooks()
        .endpoints()
        .rotate_secret("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/webhooks/endpoints/id/rotate-secret"]
    );
}

#[tokio::test]
async fn retrieve_secret() {
    let (client, requests) = mock(200, Some("application/json"), r#"{"secret":"sample"}"#);
    client
        .webhooks()
        .endpoints()
        .retrieve_secret("id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/webhooks/endpoints/id/secret"]
    );
}

#[tokio::test]
async fn test() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"attempts":-2147483648,"created_at":"2023-12-31T23:59:59.999-05:30","endpoint":"webhook_endpoint_id_44","event":"event_id_47","event_type":"sample","id":"webhook_delivery_id_13","manual":true,"status":"in_flight"}"#,
    );
    client
        .webhooks()
        .endpoints()
        .test("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/webhooks/endpoints/id/test"]
    );
}

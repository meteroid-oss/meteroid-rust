// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"available_currencies":["sample"],"currency":"sample","environment":"staging","id":"tenant_id_44","livemode":false,"name":"sample"}"#,
    );
    client.tenant_api().retrieve().await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/tenant"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"available_currencies":["sample"],"currency":"sample","environment":"staging","id":"tenant_id_44","livemode":false,"name":"sample"}"#,
    );
    client
        .tenant_api()
        .update(decode::<meteroid_rs::models::UpdateTenant>(r#"{}"#))
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["PATCH /api/v2/tenant"]);
}

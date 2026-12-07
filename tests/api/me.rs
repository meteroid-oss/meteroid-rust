// this file is @generated
use crate::mock;

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"instance":{"edition":"oss"},"key":{"created_at":"2023-12-31T23:59:59.999-05:30","id":"api_token_id_5","kind":"secret_key","name":"sample"},"organization":{"id":"organization_id_56","name":"sample"},"tenant":{"currency":"sample","environment":"development","id":"tenant_id_30","livemode":true,"name":"sample"}}"#,
    );
    client.me().retrieve().await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/me"]);
}

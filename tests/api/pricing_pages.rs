// this file is @generated
use crate::mock;

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"cards":[{"free":false,"hide_price":true,"highlights":["sample"],"name":"sample","options":["sample"],"plan":{"code":"sample","id":"plan_id_49"},"popular":false,"sales_led":false}],"currencies":["sample"],"currency":"sample","family":{"code":"sample","id":"product_family_id_95"},"name":"sample","options":[{"alias":"sample","name":"sample"}]}"#,
    );
    client
        .pricing_pages()
        .retrieve("family", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/pricing-pages/family"]
    );
}

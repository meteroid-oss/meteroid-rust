// this file is @generated
use crate::mock;

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"amount":-9007199254740993,"applies_to":"usage","created_at":"2024-03-15T10:30:45.123+02:00","effective_at":"2023-12-31T23:59:59.999-05:30","id":"credit_grant_id_21","kind":"included","kind_label":"sample","priority":-2147483648,"products":[{"code":"sample","id":"product_id_65"}],"reason":"sample","remaining":-9007199254740993,"source":"overpayment","status":"active","type":"paid"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .credits()
        .grants()
        .list("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/credit-grants"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount":-9007199254740993,"applies_to":"all","created_at":"2024-03-15T10:30:45.123+02:00","effective_at":"2023-12-31T23:59:59.999-05:30","id":"credit_grant_id_17","kind":"prepaid","kind_label":"sample","priority":123456789,"products":[{"code":"sample","id":"product_id_48"}],"reason":"sample","remaining":9007199254740993,"source":"adjustment","status":"active","type":"paid"}"#,
    );
    client
        .credits()
        .grants()
        .retrieve("id_or_external_id", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/credit-grants/id"]
    );
}

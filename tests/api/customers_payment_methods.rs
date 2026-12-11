// this file is @generated
use crate::mock;

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2024-03-15T10:30:45.123+02:00","default":true,"id":"customer_payment_method_id_67","label":"sample","type":"card","updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .customers()
        .payment_methods()
        .list("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/payment-methods"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","default":true,"id":"customer_payment_method_id_47","label":"sample","type":"other","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .payment_methods()
        .retrieve("id_or_external_id", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/payment-methods/id"]
    );
}

#[tokio::test]
async fn delete() {
    let (client, requests) = mock(204, None, r#""#);
    client
        .customers()
        .payment_methods()
        .delete("id_or_external_id", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/customers/id_or_external_id/payment-methods/id"]
    );
}

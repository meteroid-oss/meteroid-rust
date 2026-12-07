// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"add_ons":[{"add_on":{"code":"sample","id":"add_on_id_61"},"quantity":-123456789}],"coupons":[{"code":"sample","id":"coupon_id_60"}],"created_at":"2024-03-15T10:30:45.123+02:00","customer":{"id":"customer_id_67","name":"sample"},"id":"checkout_session_id_39","invoicing":{"auto_finalize":false,"charge_automatically":false},"plan":{"code":"sample","id":"plan_id_69"},"status":"awaiting_payment","type":"subscription_activation"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.checkout_sessions().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/checkout-sessions"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"add_ons":[{"add_on":{"code":"sample","id":"add_on_id_53"},"quantity":-2147483648}],"coupons":[{"code":"sample","id":"coupon_id_24"}],"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_50","name":"sample"},"id":"checkout_session_id_1","invoicing":{"auto_finalize":false,"charge_automatically":true},"plan":{"code":"sample","id":"plan_id_32"},"status":"completed","type":"plan_change"}"#,
    );
    client
        .checkout_sessions()
        .create(
            decode::<meteroid_rs::models::CreateCheckoutSession>(
                r#"{"customer":"sample","plan":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/checkout-sessions"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"add_ons":[{"add_on":{"code":"sample","id":"add_on_id_53"},"quantity":-2147483648}],"coupons":[{"code":"sample","id":"coupon_id_24"}],"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_50","name":"sample"},"id":"checkout_session_id_1","invoicing":{"auto_finalize":false,"charge_automatically":true},"plan":{"code":"sample","id":"plan_id_32"},"status":"completed","type":"plan_change"}"#,
    );
    client.checkout_sessions().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/checkout-sessions/id"]
    );
}

#[tokio::test]
async fn cancel() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"add_ons":[{"add_on":{"code":"sample","id":"add_on_id_53"},"quantity":-2147483648}],"coupons":[{"code":"sample","id":"coupon_id_24"}],"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_50","name":"sample"},"id":"checkout_session_id_1","invoicing":{"auto_finalize":false,"charge_automatically":true},"plan":{"code":"sample","id":"plan_id_32"},"status":"completed","type":"plan_change"}"#,
    );
    client.checkout_sessions().cancel("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/checkout-sessions/id/cancel"]
    );
}

#[tokio::test]
async fn complete() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"add_ons":[{"add_on":{"code":"sample","id":"add_on_id_53"},"quantity":-2147483648}],"coupons":[{"code":"sample","id":"coupon_id_24"}],"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_50","name":"sample"},"id":"checkout_session_id_1","invoicing":{"auto_finalize":false,"charge_automatically":true},"plan":{"code":"sample","id":"plan_id_32"},"status":"completed","type":"plan_change"}"#,
    );
    client
        .checkout_sessions()
        .complete("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/checkout-sessions/id/complete"]
    );
}

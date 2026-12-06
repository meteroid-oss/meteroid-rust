// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"applies_to":{},"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"-0.000123"},"duration":{"type":"forever"},"id":"coupon_id_39","offer":{"code":"sample","id":"offer_id_82","name":"sample"},"redemption_count":-2147483648,"reusable":true,"updated_at":"2024-03-15T10:30:45.123+02:00"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.coupons().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/coupons"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .coupons()
        .create(
            decode::<meteroid_rs::models::CreateCoupon>(r#"{"code":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/coupons"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.coupons().retrieve("id_or_code").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/coupons/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .coupons()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateCoupon>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/coupons/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.coupons().archive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/coupons/id_or_code/archive"]
    );
}

#[tokio::test]
async fn check() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"coupon":{"code":"sample","id":"coupon_id_39"},"offer":{"code":"sample","id":"offer_id_5","name":"sample"},"refusal":{"code":"already_applied","message":"sample","reason":"expired"},"valid":true}"#,
    );
    client
        .coupons()
        .check(
            "id_or_code",
            decode::<meteroid_rs::models::CheckCoupon>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/coupons/id_or_code/check"]
    );
}

#[tokio::test]
async fn disable() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.coupons().disable("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/coupons/id_or_code/disable"]
    );
}

#[tokio::test]
async fn enable() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.coupons().enable("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/coupons/id_or_code/enable"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"applies_to":{},"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","disabled":true,"discount":{"type":"percentage","percent":"12345.6789"},"duration":{"type":"forever"},"id":"coupon_id_1","offer":{"code":"sample","id":"offer_id_38","name":"sample"},"redemption_count":-2147483648,"reusable":false,"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .coupons()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/coupons/id_or_code/unarchive"]
    );
}

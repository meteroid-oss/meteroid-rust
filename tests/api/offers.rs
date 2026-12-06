// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"archived_at":"2023-12-31T23:59:59.999-05:30","catalog":true,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"plan"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_11"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_95","window":{"duration":{"type":"forever"},"from":"start"}}],"id":"offer_id_47","name":"sample","trial":{"at_end":{"type":"convert"},"days":-2147483648,"entitlements_from":{"code":"sample","id":"plan_id_20"},"missing_payment_method":{"type":"await_payment"},"payment_method":"optional"},"updated_at":"2023-12-31T23:59:59.999-05:30","used_by":{"coupons":[{"code":"sample","id":"coupon_id_90"}],"plans":[{"code":"sample","id":"plan_id_33"}],"subscriptions":9007199254740993}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.offers().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/offers"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","catalog":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"product_family"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_62"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_57","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"offer_id_99","name":"sample","trial":{"at_end":{"type":"convert"},"days":123456789,"entitlements_from":{"code":"sample","id":"plan_id_68"},"missing_payment_method":{"type":"await_payment"},"payment_method":"required"},"updated_at":"2024-03-15T10:30:45.123+02:00","used_by":{"coupons":[{"code":"sample","id":"coupon_id_33"}],"plans":[{"code":"sample","id":"plan_id_5"}],"subscriptions":-9007199254740993}}"#,
    );
    client
        .offers()
        .create(
            decode::<meteroid_rs::models::CreateOffer>(r#"{"name":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/offers"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","catalog":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"product_family"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_62"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_57","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"offer_id_99","name":"sample","trial":{"at_end":{"type":"convert"},"days":123456789,"entitlements_from":{"code":"sample","id":"plan_id_68"},"missing_payment_method":{"type":"await_payment"},"payment_method":"required"},"updated_at":"2024-03-15T10:30:45.123+02:00","used_by":{"coupons":[{"code":"sample","id":"coupon_id_33"}],"plans":[{"code":"sample","id":"plan_id_5"}],"subscriptions":-9007199254740993}}"#,
    );
    client.offers().retrieve("id_or_code").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/offers/id_or_code"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","catalog":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"product_family"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_62"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_57","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"offer_id_99","name":"sample","trial":{"at_end":{"type":"convert"},"days":123456789,"entitlements_from":{"code":"sample","id":"plan_id_68"},"missing_payment_method":{"type":"await_payment"},"payment_method":"required"},"updated_at":"2024-03-15T10:30:45.123+02:00","used_by":{"coupons":[{"code":"sample","id":"coupon_id_33"}],"plans":[{"code":"sample","id":"plan_id_5"}],"subscriptions":-9007199254740993}}"#,
    );
    client
        .offers()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateOffer>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/offers/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","catalog":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"product_family"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_62"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_57","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"offer_id_99","name":"sample","trial":{"at_end":{"type":"convert"},"days":123456789,"entitlements_from":{"code":"sample","id":"plan_id_68"},"missing_payment_method":{"type":"await_payment"},"payment_method":"required"},"updated_at":"2024-03-15T10:30:45.123+02:00","used_by":{"coupons":[{"code":"sample","id":"coupon_id_33"}],"plans":[{"code":"sample","id":"plan_id_5"}],"subscriptions":-9007199254740993}}"#,
    );
    client.offers().archive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/offers/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"archived_at":"2024-03-15T10:30:45.123+02:00","catalog":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","description":"sample","eligibility":{"once_per":"product_family"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_62"}],"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_57","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"offer_id_99","name":"sample","trial":{"at_end":{"type":"convert"},"days":123456789,"entitlements_from":{"code":"sample","id":"plan_id_68"},"missing_payment_method":{"type":"await_payment"},"payment_method":"required"},"updated_at":"2024-03-15T10:30:45.123+02:00","used_by":{"coupons":[{"code":"sample","id":"coupon_id_33"}],"plans":[{"code":"sample","id":"plan_id_5"}],"subscriptions":-9007199254740993}}"#,
    );
    client.offers().unarchive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/offers/id_or_code/unarchive"]
    );
}

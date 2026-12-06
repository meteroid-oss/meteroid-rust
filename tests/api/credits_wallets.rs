// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"credit_on_account":9007199254740993,"denies_at_zero":false,"low_balance_thresholds":[-9007199254740993],"subscription_credit":[{"credit_on_account":9007199254740993,"subscription":{"id":"subscription_id_80"}}],"upcoming_credit":-9007199254740993,"usage_at_zero":"follow_plan","usage_only_credit":-9007199254740993}]}"#,
    );
    client
        .credits()
        .wallets()
        .list("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/wallets"]
    );
}

#[tokio::test]
async fn check() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"allowed":false,"as_of":"2024-03-15T10:30:45.123+02:00","balance":-9007199254740993,"denies_at_zero":false,"exhausted":true,"lag_ms":-9007199254740993}"#,
    );
    client
        .credits()
        .wallets()
        .check("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/wallets/check"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"credit_on_account":9007199254740993,"denies_at_zero":true,"low_balance_thresholds":[-9007199254740993],"subscription_credit":[{"credit_on_account":-9007199254740993,"subscription":{"id":"subscription_id_62"}}],"upcoming_credit":-9007199254740993,"usage_at_zero":"follow_plan","usage_only_credit":-9007199254740993}"#,
    );
    client
        .credits()
        .wallets()
        .retrieve("id_or_external_id", "wallet")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/wallets/wallet"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"credit_on_account":9007199254740993,"denies_at_zero":true,"low_balance_thresholds":[-9007199254740993],"subscription_credit":[{"credit_on_account":-9007199254740993,"subscription":{"id":"subscription_id_62"}}],"upcoming_credit":-9007199254740993,"usage_at_zero":"follow_plan","usage_only_credit":-9007199254740993}"#,
    );
    client
        .credits()
        .wallets()
        .update(
            "id_or_external_id",
            "wallet",
            decode::<meteroid_rs::models::UpdateWallet>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/customers/id_or_external_id/wallets/wallet"]
    );
}

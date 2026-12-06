// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"connected_organization":"organization_id_9","connected_tenant":"tenant_id_39","created_at":"2024-03-15T10:30:45.123+02:00","id":"connected_account_id_90","invitation":{"country":"country_code_95","email":"alice@example.com","organization_name":"sample"},"metadata":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"onboarding_completed_at":"2024-03-15T10:30:45.123+02:00","onboarding_mode":"full","platform_customer":{"id":"customer_id_12","name":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","status":"suspended","type":"express"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.connected_accounts().list(None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/connected-accounts"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"connected_organization":"organization_id_35","connected_tenant":"tenant_id_0","created_at":"2023-12-31T23:59:59.999-05:30","id":"connected_account_id_44","invitation":{"country":"country_code_78","email":"alice@example.com","organization_name":"sample"},"metadata":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"onboarding_completed_at":"2023-12-31T23:59:59.999-05:30","onboarding_mode":"express","platform_customer":{"id":"customer_id_5","name":"sample"},"revoked_at":"2024-03-15T10:30:45.123+02:00","status":"active","type":"standard","onboarding_link":{"expires_at":"2024-03-15T10:30:45.123+02:00","url":"sample"}}"#,
    );
    client
        .connected_accounts()
        .create(
            decode::<meteroid_rs::models::CreateConnectedAccount>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/connected-accounts"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"connected_organization":"organization_id_35","connected_tenant":"tenant_id_0","created_at":"2023-12-31T23:59:59.999-05:30","id":"connected_account_id_44","invitation":{"country":"country_code_78","email":"alice@example.com","organization_name":"sample"},"metadata":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"onboarding_completed_at":"2023-12-31T23:59:59.999-05:30","onboarding_mode":"express","platform_customer":{"id":"customer_id_5","name":"sample"},"revoked_at":"2024-03-15T10:30:45.123+02:00","status":"active","type":"standard"}"#,
    );
    client.connected_accounts().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/connected-accounts/id"]
    );
}

#[tokio::test]
async fn disconnect() {
    let (client, requests) = mock(204, None, r#""#);
    client.connected_accounts().disconnect("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/connected-accounts/id"]
    );
}

#[tokio::test]
async fn create_onboarding_link() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"expires_at":"2023-12-31T23:59:59.999-05:30","url":"sample"}"#,
    );
    client
        .connected_accounts()
        .create_onboarding_link(
            "id",
            decode::<meteroid_rs::models::CreateOnboardingLink>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/connected-accounts/id/onboarding-links"]
    );
}

// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"auto_issued":false,"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_41","name":"sample"},"delivery":"online","ephemeral_hours":-2147483648,"has_activation_code":true,"id":"license_id_78","instance_id":"sample","last_refreshed_at":"2023-12-31T23:59:59.999-05:30","metadata":{"alpha":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","revoked_immediately":false,"status":"revoked","subscription":{"id":"subscription_id_8"},"validity_days":-123456789}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.licenses().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/licenses"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"auto_issued":false,"created_at":"2024-03-15T10:30:45.123+02:00","customer":{"id":"customer_id_19","name":"sample"},"delivery":"offline","ephemeral_hours":-2147483648,"has_activation_code":true,"id":"license_id_13","instance_id":"sample","last_refreshed_at":"2023-12-31T23:59:59.999-05:30","metadata":{"alpha":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","revoked_immediately":true,"status":"pending","subscription":{"id":"subscription_id_88"},"validity_days":-123456789}"#,
    );
    client
        .licenses()
        .create(decode::<meteroid_rs::models::CreateLicense>(r#"{}"#), None)
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/licenses"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"auto_issued":false,"created_at":"2024-03-15T10:30:45.123+02:00","customer":{"id":"customer_id_19","name":"sample"},"delivery":"offline","ephemeral_hours":-2147483648,"has_activation_code":true,"id":"license_id_13","instance_id":"sample","last_refreshed_at":"2023-12-31T23:59:59.999-05:30","metadata":{"alpha":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","revoked_immediately":true,"status":"pending","subscription":{"id":"subscription_id_88"},"validity_days":-123456789}"#,
    );
    client.licenses().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/licenses/id"]);
}

#[tokio::test]
async fn retrieve_activation_code() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation_code":"sample"}"#,
    );
    client
        .licenses()
        .retrieve_activation_code("id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/licenses/id/activation-code"]
    );
}

#[tokio::test]
async fn revoke() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"auto_issued":false,"created_at":"2024-03-15T10:30:45.123+02:00","customer":{"id":"customer_id_19","name":"sample"},"delivery":"offline","ephemeral_hours":-2147483648,"has_activation_code":true,"id":"license_id_13","instance_id":"sample","last_refreshed_at":"2023-12-31T23:59:59.999-05:30","metadata":{"alpha":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","revoked_immediately":true,"status":"pending","subscription":{"id":"subscription_id_88"},"validity_days":-123456789}"#,
    );
    client
        .licenses()
        .revoke(
            "id",
            decode::<meteroid_rs::models::RevokeLicense>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/licenses/id/revoke"]
    );
}

#[tokio::test]
async fn sign_offline() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"license":{"auto_issued":false,"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_41","name":"sample"},"delivery":"online","ephemeral_hours":-2147483648,"has_activation_code":true,"id":"license_id_78","instance_id":"sample","last_refreshed_at":"2023-12-31T23:59:59.999-05:30","metadata":{"alpha":"sample"},"revoked_at":"2023-12-31T23:59:59.999-05:30","revoked_immediately":false,"status":"revoked","subscription":{"id":"subscription_id_8"},"validity_days":-123456789},"offline_license":"sample"}"#,
    );
    client
        .licenses()
        .sign_offline(
            "id",
            decode::<meteroid_rs::models::SignOfflineLicense>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/licenses/id/sign-offline"]
    );
}

#[tokio::test]
async fn list_signing_keys() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"endpoints":{"activate_url":"sample","events_url":"sample","jwks_url":"sample","refresh_url":"sample"},"keys":[{"created_at":"2023-12-31T23:59:59.999-05:30","kid":"sample","public_key_pem":"sample","retired_at":"2024-03-15T10:30:45.123+02:00","status":"active"}]}"#,
    );
    client.licenses().list_signing_keys().await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/licensing/signing-keys"]
    );
}

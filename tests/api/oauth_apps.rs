// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"active":false,"client_id":"sample","client_secret_hint":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"o_auth_app_id_67","name":"sample","redirect_uris":["sample"],"scopes":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.oauth_apps().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/oauth-apps"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"active":false,"client_id":"sample","client_secret_hint":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"o_auth_app_id_47","name":"sample","redirect_uris":["sample"],"scopes":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30","client_secret":"sample"}"#,
    );
    client
        .oauth_apps()
        .create(decode::<meteroid_rs::models::CreateOAuthApp>(r#"{}"#), None)
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/oauth-apps"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"active":false,"client_id":"sample","client_secret_hint":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"o_auth_app_id_47","name":"sample","redirect_uris":["sample"],"scopes":["sample"],"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.oauth_apps().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/oauth-apps/id"]);
}

#[tokio::test]
async fn delete() {
    let (client, requests) = mock(204, None, r#""#);
    client.oauth_apps().delete("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["DELETE /api/v2/oauth-apps/id"]);
}

#[tokio::test]
async fn rotate_secret() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"client_secret":"sample","client_secret_hint":"sample"}"#,
    );
    client.oauth_apps().rotate_secret("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/oauth-apps/id/rotate-secret"]
    );
}

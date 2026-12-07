// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_20","name":"sample"},"id":"sample","items":[{"type":"feature","feature":{"code":"sample","id":"feature_id_56"},"id":"sample"}],"message":"sample","source":"client","status":"declined"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.feature_requests().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/feature-requests"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_5","name":"sample"},"id":"sample","items":[{"type":"feature","feature":{"code":"sample","id":"feature_id_25"},"id":"sample"}],"message":"sample","source":"api","status":"open"}"#,
    );
    client
        .feature_requests()
        .create(
            decode::<meteroid_rs::models::CreateFeatureRequest>(
                r#"{"customer":"sample","items":[{"type":"feature","feature":"sample"}]}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/feature-requests"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_5","name":"sample"},"id":"sample","items":[{"type":"feature","feature":{"code":"sample","id":"feature_id_25"},"id":"sample"}],"message":"sample","source":"api","status":"open"}"#,
    );
    client.feature_requests().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/feature-requests/id"]
    );
}

#[tokio::test]
async fn accept() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_5","name":"sample"},"id":"sample","items":[{"type":"feature","feature":{"code":"sample","id":"feature_id_25"},"id":"sample"}],"message":"sample","source":"api","status":"open"}"#,
    );
    client
        .feature_requests()
        .accept(
            "id",
            decode::<meteroid_rs::models::AcceptFeatureRequest>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/feature-requests/id/accept"]
    );
}

#[tokio::test]
async fn decline() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","customer":{"id":"customer_id_5","name":"sample"},"id":"sample","items":[{"type":"feature","feature":{"code":"sample","id":"feature_id_25"},"id":"sample"}],"message":"sample","source":"api","status":"open"}"#,
    );
    client
        .feature_requests()
        .decline(
            "id",
            decode::<meteroid_rs::models::DeclineFeatureRequest>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/feature-requests/id/decline"]
    );
}

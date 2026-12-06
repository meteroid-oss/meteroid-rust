// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_60"},"has_draft":true,"id":"plan_id_25","listing":{"hide_price":true,"popular":false,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.plans().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/plans"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .create(
            decode::<meteroid_rs::models::CreatePlan>(r#"{"draft":{},"name":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/plans"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client.plans().retrieve("id_or_code", None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/plans/id_or_code"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdatePlan>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/plans/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client.plans().archive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/plans/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client.plans().unarchive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/plans/id_or_code/unarchive"]
    );
}

#[tokio::test]
async fn list_versions() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","number":2147483647,"status":"draft"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .plans()
        .list_versions("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/plans/id_or_code/versions"]
    );
}

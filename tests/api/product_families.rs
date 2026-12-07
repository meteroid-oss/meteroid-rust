// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"product_family_id_90","name":"sample"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.product_families().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/product-families"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"product_family_id_44","name":"sample"}"#,
    );
    client
        .product_families()
        .create(
            decode::<meteroid_rs::models::CreateProductFamily>(r#"{"name":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/product-families"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"product_family_id_44","name":"sample"}"#,
    );
    client
        .product_families()
        .retrieve("id_or_code")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/product-families/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"product_family_id_44","name":"sample"}"#,
    );
    client
        .product_families()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateProductFamily>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/product-families/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"product_family_id_44","name":"sample"}"#,
    );
    client
        .product_families()
        .archive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/product-families/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"product_family_id_44","name":"sample"}"#,
    );
    client
        .product_families()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/product-families/id_or_code/unarchive"]
    );
}

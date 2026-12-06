// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_0","keys":["sample"],"name":"sample","plural_name":"sample"}]}"#,
    );
    client.resource_types().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/resource-types"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_90","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
    );
    client
        .resource_types()
        .create(
            decode::<meteroid_rs::models::CreateResourceType>(
                r#"{"code":"sample","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/resource-types"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_90","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
    );
    client
        .resource_types()
        .retrieve("id_or_code")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/resource-types/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_90","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
    );
    client
        .resource_types()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateResourceType>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/resource-types/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_90","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
    );
    client
        .resource_types()
        .archive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/resource-types/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":["sample"]},"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"resource_type_id_90","keys":["sample"],"name":"sample","plural_name":"sample"}"#,
    );
    client
        .resource_types()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/resource-types/id_or_code/unarchive"]
    );
}

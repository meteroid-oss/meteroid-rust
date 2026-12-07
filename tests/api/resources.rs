// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"attributes":{"alpha":"sample"},"id":"resource_id_2","key":"sample","type":{"code":"sample","id":"resource_type_id_60"}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .resources()
        .list("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/resources"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":"sample"},"id":"resource_id_79","key":"sample","type":{"code":"sample","id":"resource_type_id_24"}}"#,
    );
    client
        .resources()
        .retrieve("id_or_external_id", "type", "key")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/resources/type/key"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":"sample"},"id":"resource_id_79","key":"sample","type":{"code":"sample","id":"resource_type_id_24"}}"#,
    );
    client
        .resources()
        .update(
            "id_or_external_id",
            "type",
            "key",
            decode::<meteroid_rs::models::PutResource>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PUT /api/v2/customers/id_or_external_id/resources/type/key"]
    );
}

#[tokio::test]
async fn delete() {
    let (client, requests) = mock(204, None, r#""#);
    client
        .resources()
        .delete("id_or_external_id", "type", "key")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/customers/id_or_external_id/resources/type/key"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":"sample"},"id":"resource_id_79","key":"sample","type":{"code":"sample","id":"resource_type_id_24"}}"#,
    );
    client
        .resources()
        .archive("id_or_external_id", "type", "key", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/resources/type/key/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"attributes":{"alpha":"sample"},"id":"resource_id_79","key":"sample","type":{"code":"sample","id":"resource_type_id_24"}}"#,
    );
    client
        .resources()
        .unarchive("id_or_external_id", "type", "key", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/resources/type/key/unarchive"]
    );
}

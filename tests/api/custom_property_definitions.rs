// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":2147483647,"entity_type":"feature","id":"custom_property_definition_id_47","key":"sample","name":"sample","required":false,"type":"date"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .custom_property_definitions()
        .list(None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/custom-property-definitions"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":-123456789,"entity_type":"invoice","id":"custom_property_definition_id_99","key":"sample","name":"sample","required":true,"type":"date"}"#,
    );
    client
        .custom_property_definitions()
        .create(
            decode::<meteroid_rs::models::CreateCustomPropertyDefinition>(
                r#"{"entity_type":"subscription","key":"sample","name":"sample","type":"email"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/custom-property-definitions"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":-123456789,"entity_type":"invoice","id":"custom_property_definition_id_99","key":"sample","name":"sample","required":true,"type":"date"}"#,
    );
    client
        .custom_property_definitions()
        .retrieve("id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/custom-property-definitions/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":-123456789,"entity_type":"invoice","id":"custom_property_definition_id_99","key":"sample","name":"sample","required":true,"type":"date"}"#,
    );
    client
        .custom_property_definitions()
        .update(
            "id",
            decode::<meteroid_rs::models::UpdateCustomPropertyDefinition>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/custom-property-definitions/id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":-123456789,"entity_type":"invoice","id":"custom_property_definition_id_99","key":"sample","name":"sample","required":true,"type":"date"}"#,
    );
    client
        .custom_property_definitions()
        .archive("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/custom-property-definitions/id/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"config":{},"created_at":"2024-03-15T10:30:45.123+02:00","display_order":-123456789,"entity_type":"invoice","id":"custom_property_definition_id_99","key":"sample","name":"sample","required":true,"type":"date"}"#,
    );
    client
        .custom_property_definitions()
        .unarchive("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/custom-property-definitions/id/unarchive"]
    );
}

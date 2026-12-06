// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"managed_quantity_id_90","name":"sample","on_decrease":"at_period_end","on_increase":"immediately"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.managed_quantities().list(None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/managed-quantities"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"managed_quantity_id_44","name":"sample","on_decrease":"at_period_end","on_increase":"next_period"}"#,
    );
    client
        .managed_quantities()
        .create(
            decode::<meteroid_rs::models::CreateManagedQuantity>(
                r#"{"code":"sample","name":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/managed-quantities"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"managed_quantity_id_44","name":"sample","on_decrease":"at_period_end","on_increase":"next_period"}"#,
    );
    client
        .managed_quantities()
        .retrieve("id_or_code")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/managed-quantities/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"managed_quantity_id_44","name":"sample","on_decrease":"at_period_end","on_increase":"next_period"}"#,
    );
    client
        .managed_quantities()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateManagedQuantity>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/managed-quantities/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"managed_quantity_id_44","name":"sample","on_decrease":"at_period_end","on_increase":"next_period"}"#,
    );
    client
        .managed_quantities()
        .archive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/managed-quantities/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"managed_quantity_id_44","name":"sample","on_decrease":"at_period_end","on_increase":"next_period"}"#,
    );
    client
        .managed_quantities()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/managed-quantities/id_or_code/unarchive"]
    );
}

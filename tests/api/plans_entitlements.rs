// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"cap_at","feature":"sample","id":"entitlement_id_78","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .plans()
        .entitlements()
        .list("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/plans/id_or_code/entitlements"]
    );
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"cap_at","feature":"sample","id":"entitlement_id_13","level":"customer","owner":{"id":"sample","type":"plan"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}"#,
    );
    client
        .plans()
        .entitlements()
        .create(
            "id_or_code",
            decode::<meteroid_rs::models::CreatePlanEntitlement>(
                r#"{"feature":"sample","value":{"type":"on"}}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/plans/id_or_code/entitlements"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"cap_at","feature":"sample","id":"entitlement_id_13","level":"customer","owner":{"id":"sample","type":"plan"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}"#,
    );
    client
        .plans()
        .entitlements()
        .retrieve("id_or_code", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/plans/id_or_code/entitlements/id"]
    );
}

#[tokio::test]
async fn delete() {
    let (client, requests) = mock(204, None, r#""#);
    client
        .plans()
        .entitlements()
        .delete("id_or_code", "id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/plans/id_or_code/entitlements/id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"cap_at","feature":"sample","id":"entitlement_id_13","level":"customer","owner":{"id":"sample","type":"plan"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}"#,
    );
    client
        .plans()
        .entitlements()
        .update(
            "id_or_code",
            "id",
            decode::<meteroid_rs::models::UpdatePlanEntitlement>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/plans/id_or_code/entitlements/id"]
    );
}

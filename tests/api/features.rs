// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"raise_to","feature":"sample","id":"entitlement_id_94","level":"resource_type","owner":{"id":"sample","type":"feature_everyone"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"id":"feature_id_47","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.features().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/features"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .features()
        .create(
            decode::<meteroid_rs::models::CreateFeature>(
                r#"{"code":"sample","name":"sample","type":{"type":"boolean"}}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/features"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.features().retrieve("id_or_code").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/features/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .features()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateFeature>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/features/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.features().archive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/features/id_or_code/archive"]
    );
}

#[tokio::test]
async fn disable() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.features().disable("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/features/id_or_code/disable"]
    );
}

#[tokio::test]
async fn enable() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.features().enable("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/features/id_or_code/enable"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"defaults":[{"created_at":"2024-03-15T10:30:45.123+02:00","effect":"set","feature":"sample","id":"entitlement_id_58","level":"resource_type","owner":{"id":"sample","type":"quote"},"updated_at":"2023-12-31T23:59:59.999-05:30","value":{"type":"on"}}],"id":"feature_id_99","name":"sample","status":"disabled","type":{"type":"boolean"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .features()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/features/id_or_code/unarchive"]
    );
}

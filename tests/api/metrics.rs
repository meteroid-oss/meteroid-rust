// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"aggregation":"mean","archived":true,"attributed_to":{"type":"customer"},"code":"sample","counts_money":true,"created_at":"2023-12-31T23:59:59.999-05:30","event_code":"sample","family":{"code":"sample","id":"product_family_id_83"},"filters":[{"op":"not_equal","property":"sample","values":["sample"]}],"id":"billable_metric_id_67","name":"sample"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.metrics().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/metrics"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"aggregation":"max","archived":false,"attributed_to":{"type":"customer"},"code":"sample","counts_money":false,"created_at":"2024-03-15T10:30:45.123+02:00","event_code":"sample","family":{"code":"sample","id":"product_family_id_8"},"filters":[{"op":"not_in","property":"sample","values":["sample"]}],"id":"billable_metric_id_31","name":"sample"}"#,
    );
    client
        .metrics()
        .create(
            decode::<meteroid_rs::models::CreateMetric>(r#"{"aggregation":"max","name":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/metrics"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"aggregation":"max","archived":false,"attributed_to":{"type":"customer"},"code":"sample","counts_money":false,"created_at":"2024-03-15T10:30:45.123+02:00","event_code":"sample","family":{"code":"sample","id":"product_family_id_8"},"filters":[{"op":"not_in","property":"sample","values":["sample"]}],"id":"billable_metric_id_31","name":"sample"}"#,
    );
    client.metrics().retrieve("id_or_code").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/metrics/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"aggregation":"max","archived":false,"attributed_to":{"type":"customer"},"code":"sample","counts_money":false,"created_at":"2024-03-15T10:30:45.123+02:00","event_code":"sample","family":{"code":"sample","id":"product_family_id_8"},"filters":[{"op":"not_in","property":"sample","values":["sample"]}],"id":"billable_metric_id_31","name":"sample"}"#,
    );
    client
        .metrics()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateMetric>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/metrics/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"aggregation":"max","archived":false,"attributed_to":{"type":"customer"},"code":"sample","counts_money":false,"created_at":"2024-03-15T10:30:45.123+02:00","event_code":"sample","family":{"code":"sample","id":"product_family_id_8"},"filters":[{"op":"not_in","property":"sample","values":["sample"]}],"id":"billable_metric_id_31","name":"sample"}"#,
    );
    client.metrics().archive("id_or_code", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/metrics/id_or_code/archive"]
    );
}

#[tokio::test]
async fn preview_attribution() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"additive":false,"customer_subscriptions":"12345.6789","draft_invoices":-2147483648,"from":"2024-03-15T10:30:45.123+02:00","not_billed":"-0.000123","resource_subscriptions":"12345.6789","sampled":false,"sampled_customers":123456789,"until":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .metrics()
        .preview_attribution(
            "id_or_code",
            decode::<meteroid_rs::models::PreviewAttribution>(
                r#"{"attributed_to":{"type":"customer"}}"#,
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/metrics/id_or_code/attribution/preview"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"aggregation":"max","archived":false,"attributed_to":{"type":"customer"},"code":"sample","counts_money":false,"created_at":"2024-03-15T10:30:45.123+02:00","event_code":"sample","family":{"code":"sample","id":"product_family_id_8"},"filters":[{"op":"not_in","property":"sample","values":["sample"]}],"id":"billable_metric_id_31","name":"sample"}"#,
    );
    client
        .metrics()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/metrics/id_or_code/unarchive"]
    );
}

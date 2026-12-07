// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn retrieve_unattributed() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"from":"2023-12-31T23:59:59.999-05:30","metrics":[{"from":"2023-12-31T23:59:59.999-05:30","metric":{"code":"sample","id":"billable_metric_id_88"},"name":"sample","quantity":"12345.6789","subscriptions":[{"id":"subscription_id_91"}],"to":"2024-03-15T10:30:45.123+02:00"}],"to":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .usage()
        .retrieve_unattributed("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/usage/unattributed"]
    );
}

#[tokio::test]
async fn retrieve_for_subscription() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"from":"2024-03-15T10:30:45.123+02:00","metrics":[{"groups":[{"dimensions":{"alpha":"sample"},"quantity":"-0.000123"}],"metric":{"code":"sample","id":"billable_metric_id_97"},"name":"sample","quantity":"-0.000123"}],"to":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .usage()
        .retrieve_for_subscription("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id/usage"]
    );
}

#[tokio::test]
async fn estimate() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"complete":false,"computed_at":"2024-03-15T10:30:45.123+02:00","metrics":[{"metric":{"code":"sample","id":"billable_metric_id_95"},"name":"sample"}],"timestamp":"2024-03-15T10:30:45.123+02:00","totals":[{"amount_decimal":"12345.6789"}]}"#,
    );
    client
        .usage()
        .estimate(
            "id_or_external_id",
            decode::<meteroid_rs::models::EstimateUsage>(r#"{"code":"sample"}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/subscriptions/id_or_external_id/usage/estimate"]
    );
}

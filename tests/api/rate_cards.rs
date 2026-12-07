// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_78","metric":{"code":"sample","id":"billable_metric_id_67"},"name":"sample","on_unmatched":"ignore","unit_size":"-0.000123"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.rate_cards().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/rate-cards"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_13","metric":{"code":"sample","id":"billable_metric_id_50"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]}"#,
    );
    client
        .rate_cards()
        .create(
            decode::<meteroid_rs::models::CreateRateCard>(
                r#"{"code":"sample","dimensions":["sample"],"metric":"sample","name":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/rate-cards"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_13","metric":{"code":"sample","id":"billable_metric_id_50"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]}"#,
    );
    client
        .rate_cards()
        .retrieve("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/rate-cards/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_13","metric":{"code":"sample","id":"billable_metric_id_50"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]}"#,
    );
    client
        .rate_cards()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateRateCard>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/rate-cards/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_13","metric":{"code":"sample","id":"billable_metric_id_50"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]}"#,
    );
    client
        .rate_cards()
        .archive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/rate-cards/id_or_code/archive"]
    );
}

#[tokio::test]
async fn list_changes() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"actor":{"type":"user"},"id":"entity_activity_id_2","kind":"created","occurred_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .rate_cards()
        .list_changes("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/rate-cards/id_or_code/changes"]
    );
}

#[tokio::test]
async fn update_rates() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"inserted":-9007199254740993,"rate_card":{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"money","dimensions":["sample"],"id":"rate_card_id_32","metric":{"code":"sample","id":"billable_metric_id_66"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]},"removed":-9007199254740993,"replaced":9007199254740993,"unchanged":-9007199254740993}"#,
    );
    client
        .rate_cards()
        .update_rates(
            "id_or_code",
            decode::<meteroid_rs::models::SetRates>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/rate-cards/id_or_code/rates"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","denomination":"credit_unit","dimensions":["sample"],"id":"rate_card_id_13","metric":{"code":"sample","id":"billable_metric_id_50"},"name":"sample","on_unmatched":"hold","unit_size":"-0.000123","at":"2024-02-29","rates":[{"effective_from":"2024-02-29","key":["sample"]}],"scheduled":[{"effective_from":"2024-02-29","key":["sample"]}]}"#,
    );
    client
        .rate_cards()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/rate-cards/id_or_code/unarchive"]
    );
}

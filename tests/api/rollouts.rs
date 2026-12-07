// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"counts":{"applied":-9007199254740993,"blocked":-9007199254740993,"changed":-9007199254740993,"failed":-9007199254740993,"left_out":-9007199254740993,"notices_sent":9007199254740993,"preparing":9007199254740993,"ready":9007199254740993,"sales_led":9007199254740993,"self_serve":-9007199254740993,"superseded":9007199254740993,"to_review":-9007199254740993,"total":-9007199254740993,"withdrawn":-9007199254740993,"written":9007199254740993},"created_at":"2023-12-31T23:59:59.999-05:30","currencies":["sample"],"id":"sample","kind":"indexation","name":"sample","retire_source":false,"revision":-2147483648,"settings":{"contract_cap":"contract_uplift","delay_months":-2147483648,"negotiated":"list","notice_days":-2147483648,"notify":false,"ramp":false,"review_days":123456789,"review_default":"accept","sales_led":"automatic"},"source_plan":{"code":"sample","id":"plan_id_2"},"source_versions":[2147483647],"status":"draft","totals":[{"after_monthly_amount":-9007199254740993,"before_monthly_amount":9007199254740993,"currency":"sample","subscriptions":9007199254740993}]}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.rollouts().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/rollouts"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"counts":{"applied":-9007199254740993,"blocked":-9007199254740993,"changed":9007199254740993,"failed":9007199254740993,"left_out":-9007199254740993,"notices_sent":9007199254740993,"preparing":9007199254740993,"ready":-9007199254740993,"sales_led":-9007199254740993,"self_serve":-9007199254740993,"superseded":-9007199254740993,"to_review":-9007199254740993,"total":-9007199254740993,"withdrawn":-9007199254740993,"written":-9007199254740993},"created_at":"2024-03-15T10:30:45.123+02:00","currencies":["sample"],"id":"sample","kind":"indexation","name":"sample","retire_source":false,"revision":2147483647,"settings":{"contract_cap":"contract_uplift","delay_months":2147483647,"negotiated":"keep_discount","notice_days":2147483647,"notify":false,"ramp":false,"review_days":2147483647,"review_default":"keep","sales_led":"automatic"},"source_plan":{"code":"sample","id":"plan_id_40"},"source_versions":[-2147483648],"status":"scheduled","totals":[{"after_monthly_amount":-9007199254740993,"before_monthly_amount":9007199254740993,"currency":"sample","subscriptions":9007199254740993}]}"#,
    );
    client
        .rollouts()
        .create(
            decode::<meteroid_rs::models::CreateRollout>(
                r#"{"kind":"plan_move","name":"sample","source_plan":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/rollouts"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"counts":{"applied":-9007199254740993,"blocked":-9007199254740993,"changed":9007199254740993,"failed":9007199254740993,"left_out":-9007199254740993,"notices_sent":9007199254740993,"preparing":9007199254740993,"ready":-9007199254740993,"sales_led":-9007199254740993,"self_serve":-9007199254740993,"superseded":-9007199254740993,"to_review":-9007199254740993,"total":-9007199254740993,"withdrawn":-9007199254740993,"written":-9007199254740993},"created_at":"2024-03-15T10:30:45.123+02:00","currencies":["sample"],"id":"sample","kind":"indexation","name":"sample","retire_source":false,"revision":2147483647,"settings":{"contract_cap":"contract_uplift","delay_months":2147483647,"negotiated":"keep_discount","notice_days":2147483647,"notify":false,"ramp":false,"review_days":2147483647,"review_default":"keep","sales_led":"automatic"},"source_plan":{"code":"sample","id":"plan_id_40"},"source_versions":[-2147483648],"status":"scheduled","totals":[{"after_monthly_amount":-9007199254740993,"before_monthly_amount":9007199254740993,"currency":"sample","subscriptions":9007199254740993}]}"#,
    );
    client.rollouts().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/rollouts/id"]);
}

#[tokio::test]
async fn cancel() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"counts":{"applied":-9007199254740993,"blocked":-9007199254740993,"changed":9007199254740993,"failed":9007199254740993,"left_out":-9007199254740993,"notices_sent":9007199254740993,"preparing":9007199254740993,"ready":-9007199254740993,"sales_led":-9007199254740993,"self_serve":-9007199254740993,"superseded":-9007199254740993,"to_review":-9007199254740993,"total":-9007199254740993,"withdrawn":-9007199254740993,"written":-9007199254740993},"created_at":"2024-03-15T10:30:45.123+02:00","currencies":["sample"],"id":"sample","kind":"indexation","name":"sample","retire_source":false,"revision":2147483647,"settings":{"contract_cap":"contract_uplift","delay_months":2147483647,"negotiated":"keep_discount","notice_days":2147483647,"notify":false,"ramp":false,"review_days":2147483647,"review_default":"keep","sales_led":"automatic"},"source_plan":{"code":"sample","id":"plan_id_40"},"source_versions":[-2147483648],"status":"scheduled","totals":[{"after_monthly_amount":-9007199254740993,"before_monthly_amount":9007199254740993,"currency":"sample","subscriptions":9007199254740993}]}"#,
    );
    client
        .rollouts()
        .cancel(
            "id",
            decode::<meteroid_rs::models::CancelRollout>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/rollouts/id/cancel"]
    );
}

#[tokio::test]
async fn schedule() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"counts":{"applied":-9007199254740993,"blocked":-9007199254740993,"changed":9007199254740993,"failed":9007199254740993,"left_out":-9007199254740993,"notices_sent":9007199254740993,"preparing":9007199254740993,"ready":-9007199254740993,"sales_led":-9007199254740993,"self_serve":-9007199254740993,"superseded":-9007199254740993,"to_review":-9007199254740993,"total":-9007199254740993,"withdrawn":-9007199254740993,"written":-9007199254740993},"created_at":"2024-03-15T10:30:45.123+02:00","currencies":["sample"],"id":"sample","kind":"indexation","name":"sample","retire_source":false,"revision":2147483647,"settings":{"contract_cap":"contract_uplift","delay_months":2147483647,"negotiated":"keep_discount","notice_days":2147483647,"notify":false,"ramp":false,"review_days":2147483647,"review_default":"keep","sales_led":"automatic"},"source_plan":{"code":"sample","id":"plan_id_40"},"source_versions":[-2147483648],"status":"scheduled","totals":[{"after_monthly_amount":-9007199254740993,"before_monthly_amount":9007199254740993,"currency":"sample","subscriptions":9007199254740993}]}"#,
    );
    client
        .rollouts()
        .schedule(
            "id",
            decode::<meteroid_rs::models::ScheduleRollout>(r#"{"revision":-2147483648}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/rollouts/id/schedule"]
    );
}

#[tokio::test]
async fn list_subscriptions() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"customer":{"id":"customer_id_20","name":"sample"},"notify":true,"review":"none","segment_reasons":["contract"],"status":"failed","subscription":{"id":"subscription_id_49"}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .rollouts()
        .list_subscriptions("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/rollouts/id/subscriptions"]
    );
}

#[tokio::test]
async fn list_subscription_price_changes() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"currency":"sample","effective_date":"2024-02-29","lines":[{"change":"repriced","name":"sample","usage":true}],"period_months":2147483647,"rollout":"sample"}]}"#,
    );
    client
        .rollouts()
        .list_subscription_price_changes("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id/price-changes"]
    );
}

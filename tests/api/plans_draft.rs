// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .draft()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::PlanDraft>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PUT /api/v2/plans/id_or_code/draft"]
    );
}

#[tokio::test]
async fn delete() {
    let (client, requests) = mock(204, None, r#""#);
    client.plans().draft().delete("id_or_code").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/plans/id_or_code/draft"]
    );
}

#[tokio::test]
async fn update_phases() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .draft()
        .update_phases(
            "id_or_code",
            decode::<meteroid_rs::models::PlanPhasesInput>(
                r#"{"phases":[{"offset_months":123456789}]}"#,
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PUT /api/v2/plans/id_or_code/draft/phases"]
    );
}

#[tokio::test]
async fn publish() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .draft()
        .publish("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/plans/id_or_code/draft/publish"]
    );
}

#[tokio::test]
async fn update_term() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .draft()
        .update_term(
            "id_or_code",
            decode::<meteroid_rs::models::QuoteTerm>(r#"{"term_months":-2147483648}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PUT /api/v2/plans/id_or_code/draft/term"]
    );
}

#[tokio::test]
async fn delete_term() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","family":{"code":"sample","id":"product_family_id_24"},"has_draft":false,"id":"plan_id_40","listing":{"hide_price":true,"popular":true,"sales_led":false,"unlisted":true},"name":"sample","status":"archived","type":"standard"}"#,
    );
    client
        .plans()
        .draft()
        .delete_term("id_or_code")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/plans/id_or_code/draft/term"]
    );
}

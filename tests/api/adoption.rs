// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list_accounts() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"sample","customer":"customer_id_67","days_stuck":123456789,"motion":"sample","mrr":{"amount":9007199254740993,"currency":"sample"},"name":"sample","status":"sample","unpaid":{"amount":-9007199254740993,"currency":"sample"}}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.adoption().list_accounts(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/adoption/accounts"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activated_step":"sample","definition_version":123456789,"milestones":[{"applicable":false,"code":"sample","kind":"sample","name":"sample","outside_definition":true,"required":true}]}"#,
    );
    client
        .adoption()
        .retrieve("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/adoption"]
    );
}

#[tokio::test]
async fn report_milestone() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"code":"sample","created":true,"reached_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .adoption()
        .report_milestone(
            "id_or_external_id",
            decode::<meteroid_rs::models::ReportMilestone>(r#"{"code":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/milestones"]
    );
}

#[tokio::test]
async fn delete_milestone() {
    let (client, requests) = mock(204, None, r#""#);
    client
        .adoption()
        .delete_milestone("id_or_external_id", "code")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["DELETE /api/v2/customers/id_or_external_id/milestones/code"]
    );
}

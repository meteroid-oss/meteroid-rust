// this file is @generated
use crate::mock;

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"accounting_currency":"sample","address":{},"country":"country_code_2","default":true,"id":"invoicing_entity_id_67","legal_name":"sample","net_terms":-123456789}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.invoicing_entities().list(None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/invoicing-entities"]
    );
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"accounting_currency":"sample","address":{},"country":"country_code_79","default":true,"id":"invoicing_entity_id_47","legal_name":"sample","net_terms":123456789}"#,
    );
    client.invoicing_entities().retrieve("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/invoicing-entities/id"]
    );
}

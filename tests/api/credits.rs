// this file is @generated
use crate::mock;

#[tokio::test]
async fn list_ledger() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"amount":-9007199254740993,"applies_to":"usage","balance_after":9007199254740993,"effective_at":"2023-12-31T23:59:59.999-05:30","grant":"credit_grant_id_67","id":"ledger_entry_id_39","reason":"sample","recorded_at":"2023-12-31T23:59:59.999-05:30","sequence":9007199254740993,"type":"credit"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client
        .credits()
        .list_ledger("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/credit-ledger"]
    );
}

// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"created_at":"2023-12-31T23:59:59.999-05:30","credited":-9007199254740993,"currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_40","name":"sample"},"customer_details":{"id":"customer_id_92","name":"sample"},"debt_cancelled":9007199254740993,"files":{"pdf":false,"xml":true},"id":"credit_note_id_39","invoice":{"id":"invoice_id_37","number":"sample"},"number":"sample","origin":"plan_change","refunded":-9007199254740993,"status":"finalized","subtotal":-9007199254740993,"tax":-9007199254740993,"taxes":[{"amount":-9007199254740993,"name":"sample","rate":"-0.000123","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"debt_cancellation"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.credit_notes().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/credit-notes"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","credited":9007199254740993,"currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_29","name":"sample"},"customer_details":{"id":"customer_id_2","name":"sample"},"debt_cancelled":-9007199254740993,"files":{"pdf":false,"xml":false},"id":"credit_note_id_1","invoice":{"id":"invoice_id_23","number":"sample"},"number":"sample","origin":"cancellation","refunded":9007199254740993,"status":"finalized","subtotal":-9007199254740993,"tax":9007199254740993,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"debt_cancellation"}"#,
    );
    client.credit_notes().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/credit-notes/id"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","credited":9007199254740993,"currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_29","name":"sample"},"customer_details":{"id":"customer_id_2","name":"sample"},"debt_cancelled":-9007199254740993,"files":{"pdf":false,"xml":false},"id":"credit_note_id_1","invoice":{"id":"invoice_id_23","number":"sample"},"number":"sample","origin":"cancellation","refunded":9007199254740993,"status":"finalized","subtotal":-9007199254740993,"tax":9007199254740993,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"debt_cancellation"}"#,
    );
    client
        .credit_notes()
        .update(
            "id",
            decode::<meteroid_rs::models::UpdateCreditNote>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["PATCH /api/v2/credit-notes/id"]);
}

#[tokio::test]
async fn finalize() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","credited":9007199254740993,"currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_29","name":"sample"},"customer_details":{"id":"customer_id_2","name":"sample"},"debt_cancelled":-9007199254740993,"files":{"pdf":false,"xml":false},"id":"credit_note_id_1","invoice":{"id":"invoice_id_23","number":"sample"},"number":"sample","origin":"cancellation","refunded":9007199254740993,"status":"finalized","subtotal":-9007199254740993,"tax":9007199254740993,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"debt_cancellation"}"#,
    );
    client.credit_notes().finalize("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/credit-notes/id/finalize"]
    );
}

#[tokio::test]
async fn download_pdf() {
    let (client, requests) = mock(200, Some("application/octet-stream"), r#"sample"#);
    assert_eq!(
        &client
            .credit_notes()
            .download_pdf("id")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap()[..],
        r#"sample"#.as_bytes()
    );
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/credit-notes/id/pdf"]
    );
}

#[tokio::test]
async fn void() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"created_at":"2023-12-31T23:59:59.999-05:30","credited":9007199254740993,"currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_29","name":"sample"},"customer_details":{"id":"customer_id_2","name":"sample"},"debt_cancelled":-9007199254740993,"files":{"pdf":false,"xml":false},"id":"credit_note_id_1","invoice":{"id":"invoice_id_23","number":"sample"},"number":"sample","origin":"cancellation","refunded":9007199254740993,"status":"finalized","subtotal":-9007199254740993,"tax":9007199254740993,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"debt_cancellation"}"#,
    );
    client.credit_notes().void("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/credit-notes/id/void"]
    );
}

#[tokio::test]
async fn download_xml() {
    let (client, requests) = mock(200, Some("application/octet-stream"), r#"sample"#);
    assert_eq!(
        &client
            .credit_notes()
            .download_xml("id")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap()[..],
        r#"sample"#.as_bytes()
    );
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/credit-notes/id/xml"]
    );
}

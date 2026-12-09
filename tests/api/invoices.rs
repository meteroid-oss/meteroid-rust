// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"amount_due":-9007199254740993,"amount_paid":-9007199254740993,"applied_credits":9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_8","name":"sample"},"customer_details":{"id":"customer_id_83","name":"sample"},"discount":9007199254740993,"files":{"pdf":false,"xml":false},"id":"invoice_id_67","invoice_date":"1999-12-31","net_terms":2147483647,"payment_status":"paid","period_start":"2024-02-29","promotional_credits":9007199254740993,"status":"uncollectible","subtotal":9007199254740993,"tax":-9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"-0.000123","taxable_amount":9007199254740993}],"total":-9007199254740993,"type":"one_off","updated_at":"2024-03-15T10:30:45.123+02:00"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.invoices().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/invoices"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.invoices().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/invoices/id"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .invoices()
        .update("id", decode::<meteroid_rs::models::UpdateInvoice>(r#"{}"#))
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["PATCH /api/v2/invoices/id"]);
}

#[tokio::test]
async fn finalize() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.invoices().finalize("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/invoices/id/finalize"]
    );
}

#[tokio::test]
async fn mark_paid() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .invoices()
        .mark_paid("id", decode::<meteroid_rs::models::MarkPaid>(r#"{}"#), None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/invoices/id/mark-paid"]
    );
}

#[tokio::test]
async fn mark_uncollectible() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .invoices()
        .mark_uncollectible("id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/invoices/id/mark-uncollectible"]
    );
}

#[tokio::test]
async fn create_payment_link() {
    let (client, requests) = mock(200, Some("application/json"), r#"{"url":"sample"}"#);
    client.invoices().create_payment_link("id").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/invoices/id/payment-link"]
    );
}

#[tokio::test]
async fn download_pdf() {
    let (client, requests) = mock(200, Some("application/octet-stream"), r#"sample"#);
    assert_eq!(
        &client
            .invoices()
            .download_pdf("id")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap()[..],
        r#"sample"#.as_bytes()
    );
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/invoices/id/pdf"]);
}

#[tokio::test]
async fn refresh() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.invoices().refresh("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/invoices/id/refresh"]
    );
}

#[tokio::test]
async fn void() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"amount_paid":9007199254740993,"applied_credits":-9007199254740993,"auto_collection":true,"carried_balance":-9007199254740993,"coupons":[{"amount":-9007199254740993,"name":"sample"}],"created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_details":{"id":"customer_id_31","name":"sample"},"discount":-9007199254740993,"files":{"pdf":true,"xml":true},"id":"invoice_id_81","invoice_date":"2024-02-29","net_terms":123456789,"payment_status":"carried","period_start":"1999-12-31","promotional_credits":-9007199254740993,"status":"finalized","subtotal":9007199254740993,"tax":9007199254740993,"tax_inclusive":true,"taxes":[{"amount":9007199254740993,"name":"sample","rate":"12345.6789","taxable_amount":9007199254740993}],"total":9007199254740993,"type":"final","updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.invoices().void("id", None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/invoices/id/void"]);
}

#[tokio::test]
async fn download_xml() {
    let (client, requests) = mock(200, Some("application/octet-stream"), r#"sample"#);
    assert_eq!(
        &client
            .invoices()
            .download_xml("id")
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap()[..],
        r#"sample"#.as_bytes()
    );
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/invoices/id/xml"]);
}

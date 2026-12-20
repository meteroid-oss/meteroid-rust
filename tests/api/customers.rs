// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_39","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_40","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"-0.000123","tax_code":"sample"}],"status":"reverse_charge"},"type":"individual","updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.customers().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/customers"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_1","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_44","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"12345.6789","tax_code":"sample"}],"status":"exempt"},"type":"company","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .create(decode::<meteroid_rs::models::CreateCustomer>(r#"{}"#), None)
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/customers"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_1","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_44","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"12345.6789","tax_code":"sample"}],"status":"exempt"},"type":"company","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .retrieve("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_1","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_44","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"12345.6789","tax_code":"sample"}],"status":"exempt"},"type":"company","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .update(
            "id_or_external_id",
            decode::<meteroid_rs::models::UpdateCustomer>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/customers/id_or_external_id"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_1","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_44","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"12345.6789","tax_code":"sample"}],"status":"exempt"},"type":"company","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .archive("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/archive"]
    );
}

#[tokio::test]
async fn list_payment_method_options() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"available":false,"type":"direct_debit"}]}"#,
    );
    client
        .customers()
        .list_payment_method_options("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/customers/id_or_external_id/payment-method-options"]
    );
}

#[tokio::test]
async fn create_payment_method_setup() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"type":"direct_debit","url":"sample"}"#,
    );
    client
        .customers()
        .create_payment_method_setup(
            "id_or_external_id",
            decode::<meteroid_rs::models::PaymentMethodSetupInput>(
                r#"{"return_url":"sample","type":"card"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/payment-method-setups"]
    );
}

#[tokio::test]
async fn create_portal_token() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"api_url":"sample","expires_at":"2024-03-15T10:30:45.123+02:00","token":"sample","url":"sample"}"#,
    );
    client
        .customers()
        .create_portal_token(
            "id_or_external_id",
            decode::<meteroid_rs::models::CreatePortalToken>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/portal-token"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":true,"created_at":"2023-12-31T23:59:59.999-05:30","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"id":"customer_id_1","invoicing":{"emails":["sample"],"entity":"invoicing_entity_id_44","preferred_locales":["sample"]},"name":"sample","tax":{"custom_rates":[{"name":"sample","rate":"12345.6789","tax_code":"sample"}],"status":"exempt"},"type":"company","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .customers()
        .unarchive("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/customers/id_or_external_id/unarchive"]
    );
}

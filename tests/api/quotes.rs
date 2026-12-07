// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"activation":"manual","approval":"approved","create_subscription_on_acceptance":false,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_8","name":"sample"},"customer_actions":{},"id":"quote_id_3","invoicing":{"auto_finalize":false,"charge_automatically":false,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_67"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"pending","updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.quotes().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/quotes"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .quotes()
        .create(
            decode::<meteroid_rs::models::CreateQuote>(r#"{"customer":"sample","plan":"sample"}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/quotes"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client.quotes().retrieve("id").await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/quotes/id"]);
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .quotes()
        .update(
            "id",
            decode::<meteroid_rs::models::CreateQuote>(r#"{"customer":"sample","plan":"sample"}"#),
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["PUT /api/v2/quotes/id"]);
}

#[tokio::test]
async fn accept() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .quotes()
        .accept(
            "id",
            decode::<meteroid_rs::models::AcceptQuote>(
                r#"{"email":"alice@example.com","name":"sample"}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/quotes/id/accept"]);
}

#[tokio::test]
async fn cancel() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .quotes()
        .cancel(
            "id",
            decode::<meteroid_rs::models::CancelQuote>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/quotes/id/cancel"]);
}

#[tokio::test]
async fn convert() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client.quotes().convert("id", None).await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/quotes/id/convert"]
    );
}

#[tokio::test]
async fn duplicate() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_start","approval":"not_required","create_subscription_on_acceptance":true,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_88","name":"sample"},"customer_actions":{},"id":"quote_id_79","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_57"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"cancelled","updated_at":"2024-03-15T10:30:45.123+02:00"}"#,
    );
    client
        .quotes()
        .duplicate(
            "id",
            decode::<meteroid_rs::models::DuplicateQuote>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/quotes/id/duplicate"]
    );
}

#[tokio::test]
async fn send() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"quote":{"activation":"manual","approval":"approved","create_subscription_on_acceptance":false,"created_at":"2023-12-31T23:59:59.999-05:30","currency":"sample","custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_8","name":"sample"},"customer_actions":{},"id":"quote_id_3","invoicing":{"auto_finalize":false,"charge_automatically":false,"net_terms":2147483647},"number":"sample","plan":{"code":"sample","id":"plan_id_67"},"sections":[{"body":"sample","title":"sample"}],"signers":{},"status":"pending","updated_at":"2023-12-31T23:59:59.999-05:30"},"signing_links":[{"email":"alice@example.com","name":"sample","role":"countersigner","url":"sample"}]}"#,
    );
    client
        .quotes()
        .send(
            "id",
            decode::<meteroid_rs::models::SendQuote>(r#"{}"#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/quotes/id/send"]);
}

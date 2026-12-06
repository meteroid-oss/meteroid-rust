// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"archived":false,"code":"sample","created_at":"2024-03-15T10:30:45.123+02:00","id":"credit_unit_id_90","name":"sample","plural_name":"sample","precision":2147483647,"prices":{"alpha":"-0.000123"},"updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.credit_units().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/credit-units"]);
}

#[tokio::test]
async fn create() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"credit_unit_id_44","name":"sample","plural_name":"sample","precision":-123456789,"prices":{"alpha":"12345.6789"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .credit_units()
        .create(
            decode::<meteroid_rs::models::CreateCreditUnit>(
                r#"{"code":"sample","name":"sample","plural_name":"sample","precision":123456789}"#,
            ),
            None,
        )
        .await
        .unwrap();
    assert_eq!(*requests.lock().unwrap(), ["POST /api/v2/credit-units"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"credit_unit_id_44","name":"sample","plural_name":"sample","precision":-123456789,"prices":{"alpha":"12345.6789"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client.credit_units().retrieve("id_or_code").await.unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/credit-units/id_or_code"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"credit_unit_id_44","name":"sample","plural_name":"sample","precision":-123456789,"prices":{"alpha":"12345.6789"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .credit_units()
        .update(
            "id_or_code",
            decode::<meteroid_rs::models::UpdateCreditUnit>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/credit-units/id_or_code"]
    );
}

#[tokio::test]
async fn archive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"credit_unit_id_44","name":"sample","plural_name":"sample","precision":-123456789,"prices":{"alpha":"12345.6789"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .credit_units()
        .archive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/credit-units/id_or_code/archive"]
    );
}

#[tokio::test]
async fn unarchive() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"archived":false,"code":"sample","created_at":"2023-12-31T23:59:59.999-05:30","id":"credit_unit_id_44","name":"sample","plural_name":"sample","precision":-123456789,"prices":{"alpha":"12345.6789"},"updated_at":"2023-12-31T23:59:59.999-05:30"}"#,
    );
    client
        .credit_units()
        .unarchive("id_or_code", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/credit-units/id_or_code/unarchive"]
    );
}

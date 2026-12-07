// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn export_traces() {
    let (client, requests) = mock(200, Some("application/json"), r#""otlp_traces_response_0""#);
    client
        .ai()
        .export_traces(
            decode::<meteroid_rs::models::OtlpTraces>(r#""otlp_traces_0""#),
            None,
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/events/otlp/v1/traces"]
    );
}

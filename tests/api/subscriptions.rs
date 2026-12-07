// this file is @generated
use crate::{decode, mock};

#[tokio::test]
async fn list() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"data":[{"activation":"on_start","billing_day_anchor":-2147483648,"cadence":"semiannual","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":true,"current_period":{"start":"1999-12-31"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_12","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_32"}],"applied_at":"2023-12-31T23:59:59.999-05:30","applied_coupon":"applied_coupon_id_64","dates":{"end_date":"2024-02-29","start_date":"1999-12-31"},"discount":{"type":"percentage","percent":"12345.6789"},"id":"offer_grant_id_14","source":{"coupon":{"code":"sample","id":"coupon_id_77"},"offer":{"code":"sample","id":"offer_id_73","name":"sample"},"type":"retention"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"start"}}],"id":"subscription_id_23","invoicing":{"auto_finalize":false,"charge_automatically":true,"net_terms":2147483647},"mrr":{"amount":9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_47"},"status":"trial_active","tax_inclusive":true,"updated_at":"2023-12-31T23:59:59.999-05:30"}],"has_more":true,"next_cursor":"sample"}"#,
    );
    client.subscriptions().list(None).await.unwrap();
    assert_eq!(*requests.lock().unwrap(), ["GET /api/v2/subscriptions"]);
}

#[tokio::test]
async fn retrieve() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_checkout","billing_day_anchor":123456789,"cadence":"annual","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":true,"current_period":{"start":"2024-02-29"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_5","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_99"}],"applied_at":"2024-03-15T10:30:45.123+02:00","applied_coupon":"applied_coupon_id_20","dates":{"end_date":"1999-12-31","start_date":"2024-02-29"},"discount":{"type":"percentage","percent":"-0.000123"},"id":"offer_grant_id_1","source":{"coupon":{"code":"sample","id":"coupon_id_63"},"offer":{"code":"sample","id":"offer_id_79","name":"sample"},"type":"quote"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"subscription_id_83","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":-123456789},"mrr":{"amount":-9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_71"},"status":"completed","tax_inclusive":true,"updated_at":"2023-12-31T23:59:59.999-05:30","add_ons":[{"add_on":{"code":"sample","id":"add_on_id_52"},"name":"sample","quantity":-2147483648}],"charges":[{"product":"sample","origin":"plan"}],"coupons":[{"coupon":{"code":"sample","id":"coupon_id_12"},"redeemed_at":"2024-03-15T10:30:45.123+02:00","status":"withdrawn"}],"entitlement_overrides":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"set","feature":"sample","id":"entitlement_id_49","level":"customer","owner":{"id":"sample","type":"feature"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"levels":{"alpha":"12345.6789"},"metrics_not_attributed":["sample"],"quantities":{"alpha":{"held":"12345.6789","pending":[{"effective_at":"2024-03-15T10:30:45.123+02:00","value":"-0.000123"}]}},"schedule":[{"effective_date":"2024-02-29","id":"scheduled_event_id_21","initiated_by_customer":true,"type":"phase"}],"warnings":["sample"]}"#,
    );
    client
        .subscriptions()
        .retrieve("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id"]
    );
}

#[tokio::test]
async fn update() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_checkout","billing_day_anchor":123456789,"cadence":"annual","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":true,"current_period":{"start":"2024-02-29"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_5","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_99"}],"applied_at":"2024-03-15T10:30:45.123+02:00","applied_coupon":"applied_coupon_id_20","dates":{"end_date":"1999-12-31","start_date":"2024-02-29"},"discount":{"type":"percentage","percent":"-0.000123"},"id":"offer_grant_id_1","source":{"coupon":{"code":"sample","id":"coupon_id_63"},"offer":{"code":"sample","id":"offer_id_79","name":"sample"},"type":"quote"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"subscription_id_83","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":-123456789},"mrr":{"amount":-9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_71"},"status":"completed","tax_inclusive":true,"updated_at":"2023-12-31T23:59:59.999-05:30","add_ons":[{"add_on":{"code":"sample","id":"add_on_id_52"},"name":"sample","quantity":-2147483648}],"charges":[{"product":"sample","origin":"plan"}],"coupons":[{"coupon":{"code":"sample","id":"coupon_id_12"},"redeemed_at":"2024-03-15T10:30:45.123+02:00","status":"withdrawn"}],"entitlement_overrides":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"set","feature":"sample","id":"entitlement_id_49","level":"customer","owner":{"id":"sample","type":"feature"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"levels":{"alpha":"12345.6789"},"metrics_not_attributed":["sample"],"quantities":{"alpha":{"held":"12345.6789","pending":[{"effective_at":"2024-03-15T10:30:45.123+02:00","value":"-0.000123"}]}},"schedule":[{"effective_date":"2024-02-29","id":"scheduled_event_id_21","initiated_by_customer":true,"type":"phase"}],"warnings":["sample"]}"#,
    );
    client
        .subscriptions()
        .update(
            "id_or_external_id",
            decode::<meteroid_rs::models::UpdateSubscription>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["PATCH /api/v2/subscriptions/id_or_external_id"]
    );
}

#[tokio::test]
async fn preview_cancellation() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"direction":"downgrade","documents":[{"currency":"sample","lines":[{"amount":9007199254740993,"end_date":"1999-12-31","id":"sample","kind":"credit","name":"sample","prorated":true,"start_date":"2024-02-29","tax":9007199254740993,"tax_rate":"12345.6789","taxable_amount":9007199254740993,"total":9007199254740993}],"total":9007199254740993,"type":"invoice"}],"effective_date":"2024-02-29","incomplete":false,"subscription_after":{"activation":"on_start","billing_day_anchor":2147483647,"cadence":"monthly","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":false,"current_period":{"start":"1999-12-31"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_27","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_93"}],"applied_at":"2024-03-15T10:30:45.123+02:00","applied_coupon":"applied_coupon_id_43","dates":{"end_date":"2024-02-29","start_date":"1999-12-31"},"discount":{"type":"percentage","percent":"-0.000123"},"id":"offer_grant_id_22","source":{"coupon":{"code":"sample","id":"coupon_id_4"},"offer":{"code":"sample","id":"offer_id_19","name":"sample"},"type":"retention"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"subscription_id_68","invoicing":{"auto_finalize":false,"charge_automatically":true,"net_terms":-123456789},"mrr":{"amount":-9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_40"},"status":"active","tax_inclusive":false,"updated_at":"2024-03-15T10:30:45.123+02:00","add_ons":[{"add_on":{"code":"sample","id":"add_on_id_52"},"name":"sample","quantity":123456789}],"charges":[{"product":"sample","origin":"amendment"}],"coupons":[{"coupon":{"code":"sample","id":"coupon_id_76"},"redeemed_at":"2024-03-15T10:30:45.123+02:00","status":"withdrawn"}],"entitlement_overrides":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"add","feature":"sample","id":"entitlement_id_80","level":"customer","owner":{"id":"sample","type":"quote"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"levels":{"alpha":"12345.6789"},"metrics_not_attributed":["sample"],"quantities":{"alpha":{"held":"12345.6789","pending":[{"effective_at":"2024-03-15T10:30:45.123+02:00","value":"12345.6789"}]}},"schedule":[{"effective_date":"1999-12-31","id":"scheduled_event_id_70","initiated_by_customer":false,"type":"plan_change"}],"warnings":["sample"]},"when":"date"}"#,
    );
    client
        .subscriptions()
        .preview_cancellation(
            "id_or_external_id",
            decode::<meteroid_rs::models::CancelSubscription>(r#"{}"#),
        )
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/subscriptions/id_or_external_id/cancel/preview"]
    );
}

#[tokio::test]
async fn revoke_cancellation() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_checkout","billing_day_anchor":123456789,"cadence":"annual","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":true,"current_period":{"start":"2024-02-29"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_5","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_99"}],"applied_at":"2024-03-15T10:30:45.123+02:00","applied_coupon":"applied_coupon_id_20","dates":{"end_date":"1999-12-31","start_date":"2024-02-29"},"discount":{"type":"percentage","percent":"-0.000123"},"id":"offer_grant_id_1","source":{"coupon":{"code":"sample","id":"coupon_id_63"},"offer":{"code":"sample","id":"offer_id_79","name":"sample"},"type":"quote"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"subscription_id_83","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":-123456789},"mrr":{"amount":-9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_71"},"status":"completed","tax_inclusive":true,"updated_at":"2023-12-31T23:59:59.999-05:30","add_ons":[{"add_on":{"code":"sample","id":"add_on_id_52"},"name":"sample","quantity":-2147483648}],"charges":[{"product":"sample","origin":"plan"}],"coupons":[{"coupon":{"code":"sample","id":"coupon_id_12"},"redeemed_at":"2024-03-15T10:30:45.123+02:00","status":"withdrawn"}],"entitlement_overrides":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"set","feature":"sample","id":"entitlement_id_49","level":"customer","owner":{"id":"sample","type":"feature"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"levels":{"alpha":"12345.6789"},"metrics_not_attributed":["sample"],"quantities":{"alpha":{"held":"12345.6789","pending":[{"effective_at":"2024-03-15T10:30:45.123+02:00","value":"-0.000123"}]}},"schedule":[{"effective_date":"2024-02-29","id":"scheduled_event_id_21","initiated_by_customer":true,"type":"phase"}],"warnings":["sample"]}"#,
    );
    client
        .subscriptions()
        .revoke_cancellation("id_or_external_id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/subscriptions/id_or_external_id/cancel/revoke"]
    );
}

#[tokio::test]
async fn end_grant() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"activation":"on_checkout","billing_day_anchor":123456789,"cadence":"annual","created_at":"2024-03-15T10:30:45.123+02:00","currency":"sample","currency_provisional":true,"current_period":{"start":"2024-02-29"},"custom_properties":{"alpha":{"key":"value","count":3,"ratio":0.5,"flags":[true,false],"nested":{"ok":true}}},"customer":{"id":"customer_id_5","name":"sample"},"dates":{"start_date":"2024-02-29"},"grants":[{"type":"discount","add_ons":[{"code":"sample","id":"add_on_id_99"}],"applied_at":"2024-03-15T10:30:45.123+02:00","applied_coupon":"applied_coupon_id_20","dates":{"end_date":"1999-12-31","start_date":"2024-02-29"},"discount":{"type":"percentage","percent":"-0.000123"},"id":"offer_grant_id_1","source":{"coupon":{"code":"sample","id":"coupon_id_63"},"offer":{"code":"sample","id":"offer_id_79","name":"sample"},"type":"quote"},"status":"withdrawn","window":{"duration":{"type":"forever"},"from":"billing_start"}}],"id":"subscription_id_83","invoicing":{"auto_finalize":true,"charge_automatically":true,"net_terms":-123456789},"mrr":{"amount":-9007199254740993,"currency":"sample"},"plan":{"code":"sample","id":"plan_id_71"},"status":"completed","tax_inclusive":true,"updated_at":"2023-12-31T23:59:59.999-05:30","add_ons":[{"add_on":{"code":"sample","id":"add_on_id_52"},"name":"sample","quantity":-2147483648}],"charges":[{"product":"sample","origin":"plan"}],"coupons":[{"coupon":{"code":"sample","id":"coupon_id_12"},"redeemed_at":"2024-03-15T10:30:45.123+02:00","status":"withdrawn"}],"entitlement_overrides":[{"created_at":"2023-12-31T23:59:59.999-05:30","effect":"set","feature":"sample","id":"entitlement_id_49","level":"customer","owner":{"id":"sample","type":"feature"},"updated_at":"2024-03-15T10:30:45.123+02:00","value":{"type":"on"}}],"levels":{"alpha":"12345.6789"},"metrics_not_attributed":["sample"],"quantities":{"alpha":{"held":"12345.6789","pending":[{"effective_at":"2024-03-15T10:30:45.123+02:00","value":"-0.000123"}]}},"schedule":[{"effective_date":"2024-02-29","id":"scheduled_event_id_21","initiated_by_customer":true,"type":"phase"}],"warnings":["sample"]}"#,
    );
    client
        .subscriptions()
        .end_grant("id_or_external_id", "id", None)
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["POST /api/v2/subscriptions/id_or_external_id/grants/id/end"]
    );
}

#[tokio::test]
async fn retrieve_upcoming_invoice() {
    let (client, requests) = mock(
        200,
        Some("application/json"),
        r#"{"amount_due":-9007199254740993,"applied_credits":9007199254740993,"credit_estimate_shared":true,"credits":[{"amount":9007199254740993,"before_tax":true,"kind":"prepaid","label":"sample"}],"currency":"sample","discount":-9007199254740993,"due_date":"2024-02-29","finalized_on":"1999-12-31","invoice_date":"2024-02-29","invoiced":false,"lines":[{"amount":9007199254740993,"end_date":"1999-12-31","id":"sample","kind":"charge","name":"sample","prorated":false,"start_date":"1999-12-31","tax":9007199254740993,"tax_rate":"-0.000123","taxable_amount":-9007199254740993,"total":-9007199254740993}],"net_terms":-123456789,"period_end":"1999-12-31","period_start":"2024-02-29","plan":{"code":"sample","id":"plan_id_10"},"promotional_credits":9007199254740993,"subscription":{"id":"subscription_id_53"},"subtotal":-9007199254740993,"tax":9007199254740993,"total":-9007199254740993}"#,
    );
    client
        .subscriptions()
        .retrieve_upcoming_invoice("id_or_external_id")
        .await
        .unwrap();
    assert_eq!(
        *requests.lock().unwrap(),
        ["GET /api/v2/subscriptions/id_or_external_id/upcoming-invoice"]
    );
}

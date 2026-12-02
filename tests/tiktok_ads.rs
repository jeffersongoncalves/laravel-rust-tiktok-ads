use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel::time::civil::date;
use laravel_rust_tiktok_ads::{Report, TiktokAds, TiktokAdsConfig, TiktokAdsError};
use serde_json::{Value, json};

fn tiktok() -> TiktokAds {
    TiktokAds::new(TiktokAdsConfig {
        access_token: "tok".into(),
        advertiser_id: Some("123".into()),
        ..TiktokAdsConfig::default()
    })
}

#[tokio::test]
async fn calls_the_marketing_api() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let http = client::fake().with("*", json!({ "code": 0, "message": "OK", "data": {} }));
            let ads = tiktok();
            ads.advertiser_info(None).await.unwrap();
            ads.create_campaign("Launch", "TRAFFIC", None, None, Some("999"))
                .await
                .unwrap();
            ads.ad_groups(Some("c1"), None).await.unwrap();
            ads.report(&Report::new(date(2026, 11, 1), date(2026, 11, 30)), None)
                .await
                .unwrap();

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://business-api.tiktok.com/open_api/v1.3/advertiser/info/?advertiser_ids=%5B%22123%22%5D"
            );
            assert_eq!(sent[0].header("access-token"), Some("tok"));

            let body: Value = sent[1].json().unwrap();
            assert_eq!(body["advertiser_id"], "999");
            assert_eq!(body["budget_mode"], "BUDGET_MODE_DAY");
            assert!(body.get("budget").is_none(), "null budget is left out");

            assert!(sent[2].url().contains("campaign_ids=%5B%22c1%22%5D"));
            let body: Value = sent[3].json().unwrap();
            assert_eq!(body["start_date"], "2026-11-01");
            assert_eq!(body["metrics"][3], "conversion");
        })
        .await;
}

#[tokio::test]
async fn errors() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                json!({ "code": 40105, "message": "Access token is incorrect or has been revoked." }),
            );
            let Err(TiktokAdsError::Api { code, message }) = tiktok().audiences(None).await else {
                panic!("expected an API error");
            };
            assert_eq!(code, 40105);
            assert!(message.starts_with("Access token"));
            assert!(matches!(
                TiktokAds::default().campaigns(1, 20, None).await,
                Err(TiktokAdsError::MissingAdvertiser)
            ));
        })
        .await;
}

//! TikTok Marketing API client for Laravel for Rust: advertiser info, campaigns (list, create,
//! status), ad groups, integrated reports and custom audiences.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use laravel::time::civil::Date;
use serde_json::{Map, Value, json};

/// Package config, read from `TIKTOK_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TiktokAdsConfig {
    /// `TIKTOK_ACCESS_TOKEN`.
    pub access_token: String,
    /// Default advertiser. `TIKTOK_ADVERTISER_ID`.
    pub advertiser_id: Option<String>,
    /// `TIKTOK_ADS_API_VERSION`, default `v1.3`.
    pub api_version: String,
}

impl Default for TiktokAdsConfig {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            advertiser_id: None,
            api_version: "v1.3".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum TiktokAdsError {
    /// No advertiser id passed or configured.
    MissingAdvertiser,
    /// TikTok refused the call: an error status, or a body `code` other than 0.
    Api {
        code: i64,
        message: String,
    },
    Http(client::Error),
}

impl fmt::Display for TiktokAdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingAdvertiser => {
                f.write_str("advertiser_id required (pass explicitly or set TIKTOK_ADVERTISER_ID)")
            }
            Self::Api { code, message } => write!(f, "TikTok API error ({code}): {message}"),
            Self::Http(error) => write!(f, "TikTok request failed: {error}"),
        }
    }
}

impl std::error::Error for TiktokAdsError {}

pub type Result<T> = std::result::Result<T, TiktokAdsError>;

/// Report settings for [`TiktokAds::report`].
#[derive(Debug, Clone, PartialEq)]
pub struct Report<'a> {
    pub start: Date,
    pub end: Date,
    /// Default `["campaign_id"]`.
    pub dimensions: Vec<&'a str>,
    /// Default `["spend", "impressions", "clicks", "conversion"]`.
    pub metrics: Vec<&'a str>,
    /// Default `AUCTION_CAMPAIGN`.
    pub data_level: &'a str,
    /// Default `BASIC`.
    pub report_type: &'a str,
}

impl Report<'_> {
    #[must_use]
    pub fn new(start: Date, end: Date) -> Self {
        Self {
            start,
            end,
            dimensions: vec!["campaign_id"],
            metrics: vec!["spend", "impressions", "clicks", "conversion"],
            data_level: "AUCTION_CAMPAIGN",
            report_type: "BASIC",
        }
    }
}

/// TikTok Marketing API client.
#[derive(Debug, Clone, Default)]
pub struct TiktokAds {
    config: TiktokAdsConfig,
}

#[allow(clippy::missing_errors_doc)]
impl TiktokAds {
    #[must_use]
    pub fn new(config: TiktokAdsConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(format!(
                "https://business-api.tiktok.com/open_api/{}",
                self.config.api_version
            ))
            .header("Access-Token", &self.config.access_token)
            .accept_json()
    }

    fn advertiser(&self, advertiser_id: Option<&str>) -> Result<String> {
        advertiser_id
            .or(self.config.advertiser_id.as_deref())
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or(TiktokAdsError::MissingAdvertiser)
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(TiktokAdsError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        let code = body["code"].as_i64();
        if response.failed() || code.is_some_and(|code| code != 0) {
            return Err(TiktokAdsError::Api {
                code: code.unwrap_or_else(|| response.status().as_u16().into()),
                message: body["message"]
                    .as_str()
                    .map_or_else(|| response.text().into_owned(), str::to_owned),
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: &[(&str, String)]) -> Result<Value> {
        Self::send(self.http().get(path).query(query.to_vec())).await
    }

    pub async fn post(&self, path: &str, data: Value) -> Result<Value> {
        Self::send(self.http().post(path).json(data)).await
    }

    pub async fn advertiser_info(&self, advertiser_id: Option<&str>) -> Result<Value> {
        let ids = json!([self.advertiser(advertiser_id)?]).to_string();
        self.get("/advertiser/info/", &[("advertiser_ids", ids)])
            .await
    }

    pub async fn campaigns(
        &self,
        page: u32,
        page_size: u32,
        advertiser_id: Option<&str>,
    ) -> Result<Value> {
        self.get(
            "/campaign/get/",
            &[
                ("advertiser_id", self.advertiser(advertiser_id)?),
                ("page", page.to_string()),
                ("page_size", page_size.to_string()),
            ],
        )
        .await
    }

    /// `budget_mode` defaults to `BUDGET_MODE_DAY`; `budget` is left out when `None`.
    pub async fn create_campaign(
        &self,
        name: &str,
        objective: &str,
        budget_mode: Option<&str>,
        budget: Option<f64>,
        advertiser_id: Option<&str>,
    ) -> Result<Value> {
        let mut data = Map::new();
        data.insert(
            "advertiser_id".into(),
            self.advertiser(advertiser_id)?.into(),
        );
        data.insert("campaign_name".into(), name.into());
        data.insert("objective_type".into(), objective.into());
        data.insert(
            "budget_mode".into(),
            budget_mode.unwrap_or("BUDGET_MODE_DAY").into(),
        );
        if let Some(budget) = budget {
            data.insert("budget".into(), budget.into());
        }
        self.post("/campaign/create/", data.into()).await
    }

    /// `status` such as `ENABLE`, `DISABLE`, `DELETE`.
    pub async fn update_campaign_status(
        &self,
        campaign_ids: &[&str],
        status: &str,
        advertiser_id: Option<&str>,
    ) -> Result<Value> {
        self.post(
            "/campaign/status/update/",
            json!({
                "advertiser_id": self.advertiser(advertiser_id)?,
                "campaign_ids": campaign_ids,
                "opt_status": status,
            }),
        )
        .await
    }

    /// Every ad group, or only the ones of `campaign_id`.
    pub async fn ad_groups(
        &self,
        campaign_id: Option<&str>,
        advertiser_id: Option<&str>,
    ) -> Result<Value> {
        let mut query = vec![("advertiser_id", self.advertiser(advertiser_id)?)];
        if let Some(id) = campaign_id {
            query.push(("campaign_ids", json!([id]).to_string()));
        }
        self.get("/adgroup/get/", &query).await
    }

    pub async fn report(&self, report: &Report<'_>, advertiser_id: Option<&str>) -> Result<Value> {
        self.post(
            "/report/integrated/get/",
            json!({
                "advertiser_id": self.advertiser(advertiser_id)?,
                "report_type": report.report_type,
                "dimensions": report.dimensions,
                "metrics": report.metrics,
                "data_level": report.data_level,
                "start_date": report.start.to_string(),
                "end_date": report.end.to_string(),
            }),
        )
        .await
    }

    pub async fn audiences(&self, advertiser_id: Option<&str>) -> Result<Value> {
        self.get(
            "/dmp/custom_audience/list/",
            &[("advertiser_id", self.advertiser(advertiser_id)?)],
        )
        .await
    }
}

/// Reads `TIKTOK_*` env vars and registers a shared [`TiktokAds`].
pub struct TiktokAdsServiceProvider;

impl ServiceProvider for TiktokAdsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(TiktokAdsConfig {
            access_token: env.get("TIKTOK_ACCESS_TOKEN").unwrap_or_default(),
            advertiser_id: env
                .get::<String>("TIKTOK_ADVERTISER_ID")
                .filter(|id| !id.is_empty()),
            api_version: env
                .get::<String>("TIKTOK_ADS_API_VERSION")
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| TiktokAdsConfig::default().api_version),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<TiktokAdsConfig>().clone();
        app.instance(TiktokAds::new(config));
    }
}

![Laravel Rust TikTok Ads](banners/laravel-rust-tiktok-ads.png)

# Laravel Rust TikTok Ads

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-tiktok-ads?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-tiktok-ads/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-tiktok-ads/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-tiktok-ads/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-tiktok-ads?style=flat-square)](LICENSE.md)

TikTok Marketing API client for [Laravel for Rust](https://laravel.com/rust). It covers:

- advertiser info;
- campaigns: list, create and change status;
- ad groups;
- integrated reports;
- custom audiences.

Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-tiktok-ads](https://github.com/jeffersongoncalves/laravel-tiktok-ads).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-tiktok-ads = { git = "https://github.com/jeffersongoncalves/laravel-rust-tiktok-ads" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_tiktok_ads::TiktokAdsServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `TIKTOK_ACCESS_TOKEN` | — | Marketing API access token (sent as `Access-Token`) |
| `TIKTOK_ADVERTISER_ID` | — | Default advertiser |
| `TIKTOK_ADS_API_VERSION` | `v1.3` | API version in the URL |

## Usage

```rust
use laravel::container::Inject;
use laravel::time::civil::date;
use laravel_rust_tiktok_ads::{Report, TiktokAds, TiktokAdsError};

async fn example(tiktok: Inject<TiktokAds>) -> Result<(), TiktokAdsError> {
    tiktok.advertiser_info(None).await?;
    tiktok.campaigns(1, 20, None).await?;
    tiktok.create_campaign("Launch", "TRAFFIC", None, Some(50.0), None).await?; // BUDGET_MODE_DAY
    tiktok.update_campaign_status(&["1800000000"], "DISABLE", None).await?;
    tiktok.ad_groups(Some("1800000000"), None).await?;

    let report = Report { metrics: vec!["spend", "clicks"], ..Report::new(date(2026, 11, 1), date(2026, 11, 30)) };
    tiktok.report(&report, None).await?;
    tiktok.audiences(None).await?;
    Ok(())
}
```

Each method takes an optional advertiser id as its last argument, which overrides `TIKTOK_ADVERTISER_ID`. Every call returns TikTok's JSON as `serde_json::Value`.

Errors:

- `MissingAdvertiser`: no advertiser id was passed or configured.
- `Api { code, message }`: TikTok refused the call. TikTok answers most errors with HTTP 200 and a body `code` other than 0, so the crate checks both.
- `Http`: the request itself failed.

The PHP package returned the raw response; this crate returns the error instead.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).

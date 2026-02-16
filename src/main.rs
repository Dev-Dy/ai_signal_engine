use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tokio::time::{sleep, Duration};
use tokio_tungstenite::connect_async;
use url::Url;

#[derive(Debug, Deserialize)]
struct TradeMessage {
    p: String,
    q: String,
}

#[derive(Serialize)]
struct MlRequest {
    return_1: f64,
    return_3: f64,
    return_5: f64,
    return_10: f64,
    volatility_3: f64,
    volatility_5: f64,
    volatility_10: f64,
    volume_change: f64,
    volume_ma_5: f64,
}

#[derive(Debug, Deserialize)]
struct MlResponse {
    signal: String,
    confidence: f64,
}

#[tokio::main]
async fn main() {
    println!("Starting AI Signal Engine...");

    let health_endpoint = "http://localhost:8000/health";
    if !wait_for_ml_api(health_endpoint, 10, Duration::from_secs(1)).await {
        eprintln!("ML API did not become healthy. Start training/inference_api.py first.");
        return;
    }

    let ai_endpoint = "http://localhost:8000/predict".to_string();
    let mut backoff_seconds = 1_u64;

    loop {
        match run_engine(&ai_endpoint).await {
            Ok(_) => eprintln!("Binance stream closed. Reconnecting..."),
            Err(e) => eprintln!("Engine error: {e}"),
        }

        sleep(Duration::from_secs(backoff_seconds)).await;
        backoff_seconds = (backoff_seconds * 2).min(30);

        if !wait_for_ml_api(health_endpoint, 1, Duration::from_secs(0)).await {
            eprintln!("ML API unhealthy. Waiting before reconnecting websocket...");
            let _ = wait_for_ml_api(health_endpoint, 60, Duration::from_secs(1)).await;
        }
    }
}

async fn run_engine(ai_endpoint: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = Url::parse("wss://stream.binance.com:9443/ws/btcusdt@trade")?;
    let mut prices: VecDeque<f64> = VecDeque::with_capacity(64);
    let mut volumes: VecDeque<f64> = VecDeque::with_capacity(64);
    let mut returns_1: VecDeque<f64> = VecDeque::with_capacity(64);

    println!("Connecting to Binance...");
    let (ws_stream, _) = connect_async(url).await?;
    println!("Connected to Binance.");

    let (_, mut read) = ws_stream.split();

    while let Some(message) = read.next().await {
        let msg = message?;
        if !msg.is_text() {
            continue;
        }

        let text = msg.into_text()?;
        let trade = match serde_json::from_str::<TradeMessage>(&text) {
            Ok(t) => t,
            Err(_) => continue,
        };

        let price = match trade.p.parse::<f64>() {
            Ok(p) if p > 0.0 => p,
            _ => continue,
        };

        let volume = match trade.q.parse::<f64>() {
            Ok(v) if v >= 0.0 => v,
            _ => continue,
        };

        if let Some(prev_price) = prices.back().copied() {
            if let Some(r1) = pct_change(price, prev_price) {
                returns_1.push_back(r1);
                if returns_1.len() > 64 {
                    returns_1.pop_front();
                }
            }
        }

        prices.push_back(price);
        if prices.len() > 64 {
            prices.pop_front();
        }

        volumes.push_back(volume);
        if volumes.len() > 64 {
            volumes.pop_front();
        }

        let Some(prev_price) = lag(&prices, 1) else {
            continue;
        };

        let diff = ((price - prev_price).abs() / prev_price) * 100.0;
        if diff <= 0.05 {
            continue;
        }

        // Need enough history for lagged returns and rolling stats.
        let Some(price_lag3) = lag(&prices, 3) else {
            continue;
        };
        let Some(price_lag5) = lag(&prices, 5) else {
            continue;
        };
        let Some(price_lag10) = lag(&prices, 10) else {
            continue;
        };

        let Some(return_1) = pct_change(price, prev_price) else {
            continue;
        };
        let Some(return_3) = pct_change(price, price_lag3) else {
            continue;
        };
        let Some(return_5) = pct_change(price, price_lag5) else {
            continue;
        };
        let Some(return_10) = pct_change(price, price_lag10) else {
            continue;
        };

        let Some(volatility_3) = rolling_std_last(&returns_1, 3) else {
            continue;
        };
        let Some(volatility_5) = rolling_std_last(&returns_1, 5) else {
            continue;
        };
        let Some(volatility_10) = rolling_std_last(&returns_1, 10) else {
            continue;
        };

        let Some(prev_volume) = lag(&volumes, 1) else {
            continue;
        };
        let Some(volume_change) = pct_change(volume, prev_volume) else {
            continue;
        };

        let Some(volume_ma_5) = rolling_mean_last(&volumes, 5) else {
            continue;
        };

        match get_ai_signal(
            MlRequest {
                return_1,
                return_3,
                return_5,
                return_10,
                volatility_3,
                volatility_5,
                volatility_10,
                volume_change,
                volume_ma_5,
            },
            ai_endpoint,
        )
        .await
        {
            Ok(resp) => {
                if resp.confidence > 0.6 {
                    println!("Signal: {} (confidence {:.2})", resp.signal, resp.confidence);
                }
            }
            Err(e) => {
                eprintln!("AI request failed: {e}");
            }
        }
    }

    Ok(())
}

fn lag(values: &VecDeque<f64>, n: usize) -> Option<f64> {
    if values.len() <= n {
        return None;
    }
    values.get(values.len() - 1 - n).copied()
}

fn pct_change(current: f64, previous: f64) -> Option<f64> {
    if !current.is_finite() || !previous.is_finite() || previous <= 0.0 {
        return None;
    }
    Some((current - previous) / previous)
}

fn rolling_mean_last(values: &VecDeque<f64>, n: usize) -> Option<f64> {
    if values.len() < n {
        return None;
    }

    let sum: f64 = values.iter().rev().take(n).sum();
    Some(sum / n as f64)
}

fn rolling_std_last(values: &VecDeque<f64>, n: usize) -> Option<f64> {
    if values.len() < n {
        return None;
    }

    let window: Vec<f64> = values.iter().rev().take(n).copied().collect();
    let mean = window.iter().sum::<f64>() / n as f64;
    let variance = window.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n as f64;

    Some(variance.sqrt())
}

async fn wait_for_ml_api(endpoint: &str, retries: usize, delay: Duration) -> bool {
    let client = reqwest::Client::new();

    for attempt in 0..=retries {
        match client
            .get(endpoint)
            .timeout(Duration::from_secs(3))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => return true,
            Ok(resp) => {
                eprintln!(
                    "ML health check failed with status {} (attempt {}/{})",
                    resp.status(),
                    attempt + 1,
                    retries + 1
                );
            }
            Err(e) => {
                eprintln!(
                    "ML health check request failed: {} (attempt {}/{})",
                    e,
                    attempt + 1,
                    retries + 1
                );
            }
        }

        if attempt < retries && delay > Duration::from_secs(0) {
            sleep(delay).await;
        }
    }

    false
}

async fn get_ai_signal(
    request: MlRequest,
    endpoint: &str,
) -> Result<MlResponse, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();

    let response = client
        .post(endpoint)
        .json(&request)
        .timeout(Duration::from_secs(5))
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_else(|_| "<no body>".to_string());
        return Err(format!("AI API returned {}: {}", status, body).into());
    }

    let data = response.json::<MlResponse>().await?;
    Ok(data)
}

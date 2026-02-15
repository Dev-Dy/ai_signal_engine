use serde::Deserialize;
use tokio_tungstenite::connect_async;
use url::Url;

#[derive(Debug, Deserialize)]
pub struct TradeMessage {
    pub p: String,
}

pub async fn connect_binance() -> tokio_tungstenite::WebSocketStream<
    tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
> {
    let url = Url::parse("wss://stream.binance.com:9443/ws/btcusdt@trade")
        .unwrap();

    let (ws_stream, _) = connect_async(url)
        .await
        .expect("Failed to connect");

    ws_stream
}

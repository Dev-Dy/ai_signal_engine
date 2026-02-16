#[derive(Debug, Clone)]
pub struct MarketFeatures {
    pub price: f64,
    pub price_change: f64,
    pub volatility: f64,
    pub momentum: f64,
}

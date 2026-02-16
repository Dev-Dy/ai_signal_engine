use std::collections::VecDeque;
use crate::features::model::MarketFeatures;

pub struct FeatureEngine {
    window: VecDeque<f64>,
    max_size: usize,
}

impl FeatureEngine {
    pub fn new(window_size: usize) -> Self {
        Self {
            window: VecDeque::with_capacity(window_size),
            max_size: window_size,
        }
    }

    pub fn update(&mut self, price: f64) -> Option<MarketFeatures> {
        // Add new price
        self.window.push_back(price);

        // Keep window size fixed
        if self.window.len() > self.max_size {
            self.window.pop_front();
        }

        // Need enough data
        if self.window.len() < self.max_size {
            return None;
        }

        let first = *self.window.front().unwrap();
        let last = *self.window.back().unwrap();

        // Price change
        let price_change = (last - first) / first;

        // Momentum (last 2 ticks)
        let momentum = if self.window.len() >= 2 {
            let prev = self.window[self.window.len() - 2];
            (last - prev) / prev
        } else {
            0.0
        };

        // Volatility (simple std deviation)
        let mean = self.window.iter().sum::<f64>() / self.window.len() as f64;
        let variance = self
            .window
            .iter()
            .map(|p| (p - mean).powi(2))
            .sum::<f64>()
            / self.window.len() as f64;

        let volatility = variance.sqrt();

        Some(MarketFeatures {
            price: last,
            price_change,
            volatility,
            momentum,
        })
    }
}

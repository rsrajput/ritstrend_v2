//! Cross-sectional breadth derived from the loaded stock universe.
use crate::analysis::StockAnalysis;

#[derive(Debug, Clone, Default)]
pub struct BreadthSummary {
    pub above_ema50: usize,
    pub above_sma200: usize,
    pub total_with_ema50: usize,
    pub total_with_sma200: usize,
    pub leaders: Vec<String>,
    pub mediocre: Vec<String>,
    pub laggards: Vec<String>,
}

impl BreadthSummary {
    pub fn calculate(stocks: &[StockAnalysis]) -> Self {
        let mut out = Self::default();
        for s in stocks {
            if let (Some(c), Some(e)) = (s.latest_close, s.setups.ema50) {
                out.total_with_ema50 += 1;
                if c > e { out.above_ema50 += 1; }
            }
            if let (Some(c), Some(m)) = (s.latest_close, s.sma200) {
                out.total_with_sma200 += 1;
                if c > m { out.above_sma200 += 1; }
            }
        }
        let mut ranked: Vec<&StockAnalysis> = stocks.iter()
            .filter(|s| s.relative_strength_rank.is_some()).collect();
        ranked.sort_by_key(|s| s.relative_strength_rank.unwrap_or(usize::MAX));
        let n = ranked.len();
        for (i, s) in ranked.into_iter().enumerate() {
            if i < (n + 3) / 4 { out.leaders.push(s.symbol.clone()); }
            else if i >= (n * 3) / 4 { out.laggards.push(s.symbol.clone()); }
            else { out.mediocre.push(s.symbol.clone()); }
        }
        out
    }
    pub fn pct_above_ema50(&self) -> Option<f64> {
        (self.total_with_ema50 > 0).then(|| self.above_ema50 as f64 * 100.0 / self.total_with_ema50 as f64)
    }
    pub fn pct_above_sma200(&self) -> Option<f64> {
        (self.total_with_sma200 > 0).then(|| self.above_sma200 as f64 * 100.0 / self.total_with_sma200 as f64)
    }
}

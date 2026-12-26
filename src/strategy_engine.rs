//! End-of-day setup detection. These are independent setups, not breakout aliases.
use crate::atr::AtrCalculator;
use crate::adx::AdxCalculator;
use crate::price_series::PriceSeries;

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct StrategySignals {
    pub ema9: Option<f64>,
    pub ema21: Option<f64>,
    pub ema50: Option<f64>,
    pub ema200: Option<f64>,
    pub ema_pullback_long: bool,
    pub inside_bar: bool,
    pub inside_bar_breakout: bool,
    pub undercut_reclaim: bool,
    pub gap_up_percent: Option<f64>,
    pub gap_down_percent: Option<f64>,
    pub gap_reclaim: bool,
    pub gap_up_hold: bool,
    pub avwap_from_60d_low: Option<f64>,
    pub avwap_reclaim: bool,
    pub mean_reversion_long: bool,
    pub mean_reversion_short: bool,
    pub adr20_percent: Option<f64>,
    pub average_traded_value20: Option<f64>,
    pub sma200_rising: bool,
    pub adx_rising: bool,
}

pub struct StrategyEngine;

impl StrategyEngine {
    pub fn analyze(series: &PriceSeries) -> StrategySignals {
        let mut s = StrategySignals::default();
        let n = series.len();
        if n < 22 { return s; }
        let last = &series.candles()[n - 1];
        let prev = &series.candles()[n - 2];
        s.ema9 = ema(series, 9);
        s.ema21 = ema(series, 21);
        s.ema50 = ema(series, 50);
        s.ema200 = ema(series, 200);
        let e9 = s.ema9.unwrap_or(0.0);
        let e21 = s.ema21.unwrap_or(0.0);
        let e50 = s.ema50.unwrap_or(0.0);
        let atr = AtrCalculator::atr(series, 14).unwrap_or(0.0);

        // Pullback: established short-term uptrend, recent test of EMA9/21,
        // and a bullish close back above EMA9. This is an EOD watch signal.
        if n >= 50 && e9 > e21 && e21 > e50 && last.close > e9 {
            let recent = &series.candles()[n.saturating_sub(4)..n - 1];
            s.ema_pullback_long = recent.iter().any(|c| c.low <= e21 * 1.015 && c.low >= e21 * 0.97)
                && last.close > last.open;
        }

        s.inside_bar = prev.high < series.candles()[n - 3].high
            && prev.low > series.candles()[n - 3].low;
        s.inside_bar_breakout = s.inside_bar && last.close > prev.high;

        // Undercut-and-reclaim: trades below the prior 20-session low,
        // then closes back above that level.
        if n > 21 {
            let prior_low = series.candles()[n - 21..n - 1].iter()
                .map(|c| c.low).fold(f64::INFINITY, f64::min);
            s.undercut_reclaim = last.low < prior_low && last.close > prior_low;
        }

        if prev.close > 0.0 {
            let gap = (last.open / prev.close - 1.0) * 100.0;
            if gap >= 2.0 { s.gap_up_percent = Some(gap); }
            if gap <= -2.0 { s.gap_down_percent = Some(gap); }
            // Gap-down recovery and gap-up hold are distinct EOD observations.
            s.gap_reclaim = gap <= -2.0 && last.close > prev.close;
            s.gap_up_hold = gap >= 2.0 && last.close > prev.close;
        }

        // Approximate anchored VWAP from the lowest-low candle in the last 60 sessions.
        // It is explicitly labelled as a 60-session swing-low anchor, not user-selected AVWAP.
        let start = n.saturating_sub(61);
        let anchor = series.candles()[start..n - 1].iter().enumerate()
            .min_by(|a, b| a.1.low.total_cmp(&b.1.low)).map(|(i, _)| start + i);
        if let Some(anchor) = anchor {
            let (prior_pv, prior_vol) = series.candles()[anchor..n - 1].iter().fold((0.0, 0.0), |(pv, v), c| {
                let typical = (c.high + c.low + c.close) / 3.0;
                (pv + typical * c.volume, v + c.volume)
            });
            let (current_pv, current_vol) = {
                let typical = (last.high + last.low + last.close) / 3.0;
                (prior_pv + typical * last.volume, prior_vol + last.volume)
            };
            if prior_vol > 0.0 && current_vol > 0.0 {
                let prior_avwap = prior_pv / prior_vol;
                let current_avwap = current_pv / current_vol;
                s.avwap_from_60d_low = Some(current_avwap);
                s.avwap_reclaim = prev.close <= prior_avwap && last.close > current_avwap;
            }
        }

        // Short-term countertrend extremes; these are alerts, not automatic orders.
        if atr > 0.0 && e21 > 0.0 {
            let extension = (last.close - e21) / atr;
            s.mean_reversion_long = extension <= -2.0 && last.close > last.open;
            s.mean_reversion_short = extension >= 2.5 && last.close < last.open;
        }

        let recent = &series.candles()[n.saturating_sub(20)..];
        let adr = recent.iter().filter(|c| c.close > 0.0)
            .map(|c| (c.high - c.low) / c.close * 100.0).sum::<f64>() / recent.len() as f64;
        s.adr20_percent = Some(adr);
        s.average_traded_value20 = Some(recent.iter().map(|c| c.close * c.volume).sum::<f64>() / recent.len() as f64);

        if n > 220 {
            s.sma200_rising = sma_close(series, 200, n - 1).zip(sma_close(series, 200, n - 21))
                .map(|(now, then)| now > then).unwrap_or(false);
        }
        if n > 29 {
            let current_adx = AdxCalculator::adx(series, 14);
            if let Ok(previous_series) = PriceSeries::new(series.symbol(), series.candles()[..n - 1].to_vec()) {
                s.adx_rising = current_adx.zip(AdxCalculator::adx(&previous_series, 14))
                    .map(|(now, then)| now > then).unwrap_or(false);
            }
        }
        s
    }
}

pub fn ema(series: &PriceSeries, period: usize) -> Option<f64> {
    if period == 0 || series.len() < period { return None; }
    let closes: Vec<f64> = series.closes().collect();
    let k = 2.0 / (period as f64 + 1.0);
    let mut value = closes[..period].iter().sum::<f64>() / period as f64;
    for close in closes.iter().skip(period) { value = *close * k + value * (1.0 - k); }
    Some(value)
}

fn sma_close(series: &PriceSeries, period: usize, end: usize) -> Option<f64> {
    if end + 1 < period { return None; }
    let values = &series.candles()[end + 1 - period..=end];
    Some(values.iter().map(|c| c.close).sum::<f64>() / period as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use crate::models::Candle;

    #[test]
    fn ema_uses_sma_seed_then_ema_recursion() {
        let candles = [10.0, 12.0, 14.0].iter().enumerate().map(|(i, close)| Candle {
            date: NaiveDate::from_ymd_opt(2024, 1, i as u32 + 1).unwrap(),
            open: *close, high: *close, low: *close, close: *close, volume: 100.0,
        }).collect();
        let series = PriceSeries::new("TEST", candles).unwrap();
        assert!((ema(&series, 2).unwrap() - 13.0).abs() < 1e-10);
    }
}

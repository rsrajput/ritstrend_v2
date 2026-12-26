//! CSV exports for the independent setup engines and optional risk sizing.
use anyhow::Result;
use csv::Writer;
use std::fs;
use std::path::Path;
use crate::analysis::StockAnalysis;

pub fn write_setup_report(stocks: &[StockAnalysis], dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let mut w = Writer::from_path(dir.join("SETUPS.csv"))?;
    w.write_record(["Symbol","Date","Close","EMA9","EMA21","EMA50","EMA200","EMA_Pullback","Inside_Bar","Inside_Bar_Breakout","Undercut_Reclaim","Gap_Up_Pct","Gap_Down_Pct","Gap_Reclaim","Gap_Up_Hold","AVWAP_60D_Swing_Low","AVWAP_Reclaim","Mean_Reversion_Long","Mean_Reversion_Short","ADR20_Pct","Avg_Traded_Value20","SMA200_Rising","ADX_Rising"])?;
    for a in stocks {
        let s = &a.setups;
        if !(s.ema_pullback_long || s.inside_bar || s.inside_bar_breakout || s.undercut_reclaim || s.gap_up_percent.is_some() || s.gap_down_percent.is_some() || s.gap_reclaim || s.gap_up_hold || s.avwap_reclaim || s.mean_reversion_long || s.mean_reversion_short) { continue; }
        w.write_record([
            a.symbol.clone(), a.latest_date.map(|v|v.to_string()).unwrap_or_default(), fmt(a.latest_close), fmt(s.ema9), fmt(s.ema21), fmt(s.ema50), fmt(s.ema200), b(s.ema_pullback_long), b(s.inside_bar), b(s.inside_bar_breakout), b(s.undercut_reclaim), fmt(s.gap_up_percent), fmt(s.gap_down_percent), b(s.gap_reclaim), b(s.gap_up_hold), fmt(s.avwap_from_60d_low), b(s.avwap_reclaim), b(s.mean_reversion_long), b(s.mean_reversion_short), fmt(s.adr20_percent), fmt(s.average_traded_value20), b(s.sma200_rising), b(s.adx_rising)
        ])?;
    }
    w.flush()?;
    Ok(())
}

pub fn write_position_sizing(stocks: &[StockAnalysis], dir: &Path, account_size: f64, risk_percent: f64) -> Result<()> {
    fs::create_dir_all(dir)?;
    let risk_cash = account_size * risk_percent / 100.0;
    let mut w = Writer::from_path(dir.join("POSITION_SIZING.csv"))?;
    w.write_record(["Symbol","Setup","Entry_Reference","Structural_Stop","Risk_Per_Share","Risk_Percent","Risk_Budget","Planned_Risk","Quantity","Notional_Value","Note"])?;
    for a in stocks {
        let entry = match a.latest_close { Some(v) if v > 0.0 => v, _ => continue };
        let stop = match (a.swing_low, a.atr15) { (Some(sw), Some(atr)) => sw - atr * 0.1, (Some(sw), None) => sw, _ => continue };
        if stop <= 0.0 || stop >= entry { continue; }
        let risk_per_share = entry - stop;
        let risk_limited_qty = (risk_cash / risk_per_share).floor() as u64;
        let capital_limited_qty = (account_size / entry).floor() as u64;
        let qty = risk_limited_qty.min(capital_limited_qty);
        if qty == 0 { continue; }
        let planned_risk = qty as f64 * risk_per_share;
        let setup = setup_names(a);
        if setup.is_empty() { continue; }
        w.write_record([a.symbol.clone(), setup, format!("{entry:.2}"), format!("{stop:.2}"), format!("{risk_per_share:.2}"), format!("{:.2}", risk_per_share / entry * 100.0), format!("{risk_cash:.2}"), format!("{planned_risk:.2}"), qty.to_string(), format!("{:.2}", qty as f64 * entry), "Sizing illustration only; excludes slippage, charges, liquidity and portfolio correlation".to_string()])?;
    }
    w.flush()?;
    Ok(())
}

fn setup_names(a: &StockAnalysis) -> String {
    let s=&a.setups; let mut v=Vec::new();
    if s.ema_pullback_long {v.push("EMA_PULLBACK");} if s.inside_bar_breakout {v.push("INSIDE_BAR_BREAKOUT");}
    if s.undercut_reclaim {v.push("UNDERCUT_RECLAIM");} if s.gap_reclaim {v.push("GAP_RECLAIM");}
    if s.avwap_reclaim {v.push("AVWAP_RECLAIM");} if s.mean_reversion_long {v.push("MEAN_REVERSION_LONG");}
    v.join("|")
}
fn fmt(v: Option<f64>) -> String { v.map(|x| format!("{x:.4}")).unwrap_or_default() }
fn b(v: bool) -> String { if v { "YES".into() } else { "NO".into() } }

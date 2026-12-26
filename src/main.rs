mod adx;
mod analysis;
mod atr;
mod cli;
mod config;
mod console_report;
mod indicator_engine;
mod indicators;
mod loader;
mod market_summary;
mod models;
mod near_breakout;
mod portfolio;
mod price_series;
mod ranking;
mod report;
mod score_engine;
mod screener;
mod trade_execution;
mod utils;
mod wilder;
mod strategy_engine;
mod breadth;
mod strategy_report;
mod sector;

use anyhow::{Context, Result};
use clap::Parser;

use crate::analysis::StockAnalysisBuilder;
use crate::cli::Cli;
use crate::config::Config;
use crate::console_report::ConsoleReport;
use crate::indicator_engine::IndicatorEngine;
use crate::loader::load_history;
use crate::market_summary::MarketSummary;
use crate::near_breakout::NearBreakoutEngine;
use crate::price_series::PriceSeries;
use crate::ranking::RankingEngine;
use crate::report::ReportGenerator;
use crate::screener::Screener;

fn main() -> Result<()> {
    let cli = Cli::parse();
    if let Some(capital) = cli.account_size {
        anyhow::ensure!(capital > 0.0, "--account-size must be greater than zero");
        anyhow::ensure!(cli.risk_percent > 0.0 && cli.risk_percent <= 2.0, "--risk-percent must be greater than 0 and no more than 2");
    }

    let config = Config::load(&cli.config)
        .with_context(|| format!("unable to load configuration from {}", cli.config))?;

    let tickers = utils::read_tickers(&cli.tickers_file)
        .with_context(|| format!("unable to read tickers from {}", cli.tickers_file))?;

    println!("========================================");
    println!("           RitsTrend v0.1");
    println!("========================================");
    println!("Tickers loaded : {}", tickers.len());
    println!("Data directory : {}", cli.data_dir);
    println!("Breakout       : {}", config.breakout_period);
    println!("Exit           : {}", config.exit_period);
    println!("ATR            : {}", config.atr_period);
    println!("ADX            : {}", config.adx_period);
    println!("========================================");

    let data_dir = std::path::Path::new(&cli.data_dir);
    anyhow::ensure!(
        data_dir.is_dir(),
        "market data directory '{}' does not exist. Download daily OHLCV data first: python update_data.py --tickers-file {} --output-dir {} --period 5y",
        data_dir.display(),
        cli.tickers_file,
        cli.data_dir
    );
    let mut analyses = Vec::new();

    {
        for ticker in &tickers {
            let csv_path = data_dir.join(format!("{ticker}.csv"));
            if !csv_path.exists() {
                println!("Skipping {} (missing {})", ticker, csv_path.display());
                continue;
            }

            let csv_path_str = csv_path.to_string_lossy().into_owned();
            let candles = load_history(&csv_path_str)
                .with_context(|| format!("unable to read candles from {}", csv_path_str))?;

            let series = PriceSeries::new(ticker.as_str(), candles)
                .with_context(|| format!("unable to build price series for {}", csv_path_str))?;

            let mut builder = StockAnalysisBuilder::new();
            IndicatorEngine::analyze(&series, &mut builder)
                .with_context(|| format!("unable to analyze {}", ticker))?;

            analyses.push(builder.build());
        }
    }

    anyhow::ensure!(
        !analyses.is_empty(),
        "no stock histories were loaded from '{}'. Expected one CSV per ticker, e.g. {}/RELIANCE.csv, with columns Date,Open,High,Low,Close,Volume. Run update_data.py first.",
        data_dir.display(),
        data_dir.display()
    );

    RankingEngine::rank(&mut analyses);
    // println!("\n========== FIRST 10 ANALYSES ==========");

    // for analysis in analyses.iter().take(10) {
    //     println!("{:#?}", analysis);
    // }

    let missing_files = tickers.len().saturating_sub(analyses.len());

    // Build Near Breakout watchlist (used in next dashboard revision)
    let _near_breakouts = NearBreakoutEngine::find(
        &analyses,
        config.near_breakout_distance,
        config.near_breakout_min_adx,
        config.near_breakout_max_rs_rank,
    );

    let summary = MarketSummary::from_scores(
        &crate::score_engine::ScoreEngine::score_all(
            &analyses,
            config.top_percent,
            config.volume_factor,
        ),
        missing_files,
    );

    ConsoleReport::print_with_all(
        &analyses,
        &summary,
        config.top_percent,
        config.volume_factor,
        &_near_breakouts,
        cli.all,
    );

    let buys = Screener::screen(&analyses, config.top_percent, config.volume_factor);

    let report_dir = std::path::Path::new(&cli.report_dir);
    ReportGenerator::write(&buys, report_dir, "BUY.csv")?;
    strategy_report::write_setup_report(&analyses, report_dir)?;
    let sector_map = std::path::Path::new(&cli.sector_map);
    if sector_map.exists() {
        let sector_scores = sector::calculate(&analyses, sector_map)?;
        sector::write_report(&sector_scores, report_dir)?;
        println!("Sector strength report written: {}/SECTOR_STRENGTH.csv", report_dir.display());
    }
    if let Some(account_size) = cli.account_size {
        strategy_report::write_position_sizing(&analyses, report_dir, account_size, cli.risk_percent)?;
    }

    // println!("CSV files loaded : {}", loaded_files);
    // println!("BUY candidates   : {}", buys.len());
    // println!("Report written  : {}/BUY.csv", report_dir.display());

    Ok(())
}

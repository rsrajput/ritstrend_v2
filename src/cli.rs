use clap::Parser;

/// Command-line arguments for the RitsTrend scanner.
#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "RitsTrend - an EOD trend-following scanner for NSE500 stocks"
)]
pub struct Cli {
    /// Path to the file containing the list of ticker symbols.
    #[arg(long, default_value = "nse500.txt")]
    pub tickers_file: String,

    /// Directory that contains local CSV price histories.
    #[arg(long, default_value = "data")]
    pub data_dir: String,

    /// Path to the TOML configuration file.
    #[arg(long, default_value = "config.toml")]
    pub config: String,

    /// Directory where reports should be written.
    #[arg(long, default_value = "reports")]
    pub report_dir: String,

    /// Show the detailed ATR/stop-loss table for every successfully analysed
    /// ticker instead of only the top 20 ranked stocks.
    ///
    /// This does not change the screening or ranking logic. It only changes
    /// how many analysed stocks are displayed in the detailed console table.
    #[arg(long)]
    pub all: bool,

    /// Optional trading capital used to create an illustrative position-sizing CSV.
    #[arg(long)]
    pub account_size: Option<f64>,

    /// Maximum account risk per trade as a percentage (default 0.25%).
    #[arg(long, default_value_t = 0.25)]
    pub risk_percent: f64,

    /// Optional CSV mapping with columns Symbol,Sector (default: tickers/sectors.csv).
    #[arg(long, default_value = "tickers/sectors.csv")]
    pub sector_map: String,
}

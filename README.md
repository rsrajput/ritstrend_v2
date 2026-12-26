# RitsTrend

**A Rust-based, terminal-first End-of-Day (EOD) stock screener for the Indian equity market (NSE).**

RitsTrend ranks NSE stocks and reports trend-following candidates, near-breakouts, technical setups, market breadth, and optional illustrative position sizing. It is designed for an end-of-day workflow: refresh daily OHLCV data after the market closes, run the scanner, and review the generated reports before the next trading session.

> **Data note:** RitsTrend's downloader uses Yahoo Finance through `yfinance`. It downloads daily candles; it does not provide live quotes or intraday confirmation. Data availability and symbol coverage depend on the upstream provider. Verify important prices and corporate actions independently.

## Suggested GitHub repository name

Recommended: **`ritstrend_v2`**

It is concise, descriptive, and leaves room for a future RitsTrend project covering other markets. Another good option is `ritstrend-rs` if you want the Rust implementation to be the defining identity.

## Features

- 55-session Donchian breakout screening.
- Moving-average trend filters (50-day and 200-day) and ADX trend-strength checks.
- Volume confirmation and relative-strength ranking.
- ATR-based volatility and stop-reference calculations.
- Near-breakout watchlist.
- EOD setup flags including EMA pullback, inside bar, undercut-and-reclaim, gap reclaim/hold, anchored-VWAP reclaim, and mean-reversion conditions.
- Market breadth summary based on the loaded ticker universe.
- Optional sector-strength report when a sector mapping CSV is supplied.
- Optional illustrative position-sizing report based on account capital and a per-trade risk percentage.
- CSV reports for further review in a spreadsheet.

The presence of a setup flag is a screening observation, not an instruction to place a trade. Intraday entries, order execution, portfolio correlation limits, and a validated historical backtest are not provided by this EOD workflow.

## Requirements

- Linux, macOS, or Windows.
- Rust toolchain (stable) with Cargo.
- Python 3 and `pip`.
- Internet access to download market data.

## 1. Clone the repository

After creating the GitHub repository named `ritstrend_v2` under your GitHub account:

```bash
git clone https://github.com/<YOUR_GITHUB_USERNAME>/ritstrend_v2.git
cd ritstrend_v2
```

If you are creating the repository from the existing project directory instead:

```bash
cd /path/to/ritstrend

git init
git branch -M main
git add .
git commit -m "Initial RitsTrend Rust EOD screener"
git remote add origin https://github.com/<YOUR_GITHUB_USERNAME>/ritstrend_v2.git
git push -u origin main
```

Do not commit generated market data, reports, logs, virtual environments, or Rust build output. The supplied `.gitignore` excludes these directories.

## 2. One-time Python data-downloader setup

From the repository root:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install --upgrade pip
pip install -r requirements.txt
```

On Windows PowerShell, activate the environment with:

```powershell
.venv\Scripts\Activate.ps1
```

Whenever you open a new terminal for RitsTrend, activate the environment before running the downloader:

```bash
source .venv/bin/activate
```

## 3. One-time Rust verification and release build

Run these after cloning or whenever Rust source code changes:

```bash
cargo fmt --check
cargo test
cargo build --release
```

The release executable is created at:

```text
target/release/ritstrend
```

Check the available command-line options with:

```bash
./target/release/ritstrend --help
```

## Daily workflow (after the NSE market closes)

Run all commands from the repository root. The downloader currently refreshes the requested history for every ticker; it is not an incremental one-day-only updater.

### A. Update NSE 500 data

```bash
source .venv/bin/activate
python update_data.py \
  --tickers-file tickers/nse500.txt \
  --output-dir data \
  --period 5y
```

### B. Run the NSE 500 scan

```bash
./target/release/ritstrend \
  --tickers-file tickers/nse500.txt \
  --data-dir data \
  --report-dir reports
```

### C. Update and scan Midcap 150 (optional)

```bash
python update_data.py \
  --tickers-file tickers/midcap150.txt \
  --output-dir data \
  --period 5y

./target/release/ritstrend \
  --tickers-file tickers/midcap150.txt \
  --data-dir data \
  --report-dir reports/midcap150
```

### D. Update and scan Smallcap 500 (optional)

```bash
python update_data.py \
  --tickers-file tickers/smallcap500.txt \
  --output-dir data \
  --period 5y

./target/release/ritstrend \
  --tickers-file tickers/smallcap500.txt \
  --data-dir data \
  --report-dir reports/smallcap500
```

The three universes can share the same `data/` directory because each symbol is stored in its own CSV file. Separate report directories keep each scan's output distinct. If a symbol appears in more than one universe, its history may be downloaded again when the second list is updated.

## Useful daily command variants

### Show all analysed stocks in the detailed console table

```bash
./target/release/ritstrend \
  --tickers-file tickers/nse500.txt \
  --data-dir data \
  --report-dir reports \
  --all
```

### Generate illustrative position sizing

For example, with ₹10,00,000 account capital and 0.25% maximum account risk per trade:

```bash
./target/release/ritstrend \
  --tickers-file tickers/nse500.txt \
  --data-dir data \
  --report-dir reports \
  --account-size 1000000 \
  --risk-percent 0.25
```

The sizing output is illustrative only. It does not account for slippage, brokerage, taxes, liquidity, portfolio correlation, concurrent positions, or total portfolio exposure. It is not an order recommendation.

### Use a custom configuration file

```bash
./target/release/ritstrend \
  --tickers-file tickers/nse500.txt \
  --data-dir data \
  --config config.toml \
  --report-dir reports
```

Edit `config.toml` to change the scanner's configured lookbacks and thresholds. Keep a copy of your preferred configuration before experimenting.

## Generated reports

The scanner writes reports into the directory supplied through `--report-dir`:

| File | Contents |
|---|---|
| `BUY.csv` | Stocks passing the main BUY screening rules. |
| `SETUPS.csv` | EOD setup flags and related indicator values for stocks with at least one reported setup. |
| `SECTOR_STRENGTH.csv` | Sector ranking, only when the sector mapping file exists. |
| `POSITION_SIZING.csv` | Illustrative share quantity and risk calculations, only when `--account-size` is supplied. |

The console output also includes the scan summary, market breadth for the loaded universe, setup overview, trade setup/watchlist table, and near-breakout candidates.

### Optional sector mapping

Create `tickers/sectors.csv` with a header and one row per symbol:

```csv
Symbol,Sector
RELIANCE,Energy
TCS,Information Technology
ICICIBANK,Financial Services
```

Then run the scanner normally. It looks for `tickers/sectors.csv` by default. To use a different file, pass `--sector-map path/to/sectors.csv`.

## Data files and troubleshooting

The downloader creates one CSV per NSE symbol under `data/`, for example:

```text
data/RELIANCE.csv
data/TCS.csv
data/ICICIBANK.csv
```

Each file is expected to contain daily `Date,Open,High,Low,Close,Volume` columns. The repository intentionally does not include downloaded price histories.

If the scanner reports that the data directory is missing or no stock histories were loaded:

1. Confirm you are in the repository root (`pwd`).
2. Confirm `data/` exists and contains symbol CSV files.
3. Activate `.venv` and rerun `update_data.py`.
4. Check `logs/update.log` and `logs/failed.txt` for download failures.
5. Confirm ticker symbols in the selected list are valid for the downloader's `.NS` Yahoo Finance convention.

If the source code has changed, rebuild before running the executable:

```bash
cargo fmt
cargo test
cargo build --release
```

## Command reference

```bash
# Downloader options
python update_data.py --help

# Scanner options
./target/release/ritstrend --help

# Format, test, and compile
cargo fmt
cargo test
cargo build --release

# Run the default NSE 500 EOD scan
./target/release/ritstrend --tickers-file tickers/nse500.txt --data-dir data --report-dir reports
```

## Disclaimer

RitsTrend is an educational and analytical screening tool. It is not investment advice, a broker, or an automated trading system. Technical indicators and historical price data do not guarantee future results. Validate data, signals, liquidity, risk, and suitability independently before making any investment decision.

## License

MIT. See [LICENSE](LICENSE).

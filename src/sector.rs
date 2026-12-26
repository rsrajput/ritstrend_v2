//! Optional sector-relative strength based on the supplied symbol-to-sector map.
use anyhow::{Context, Result};
use csv::ReaderBuilder;
use std::collections::BTreeMap;
use std::path::Path;
use crate::analysis::StockAnalysis;

#[derive(Debug, Clone)]
pub struct SectorScore {
    pub sector: String,
    pub members: usize,
    pub average_return6m: f64,
}

pub fn calculate(stocks: &[StockAnalysis], mapping_path: &Path) -> Result<Vec<SectorScore>> {
    let mut reader = ReaderBuilder::new().has_headers(true).from_path(mapping_path)
        .with_context(|| format!("unable to open sector map {}", mapping_path.display()))?;
    let mut mapping = BTreeMap::<String, String>::new();
    for row in reader.records() {
        let row = row?;
        if row.len() < 2 { continue; }
        let symbol = row.get(0).unwrap_or("").trim().to_ascii_uppercase();
        let sector = row.get(1).unwrap_or("").trim().to_string();
        if !symbol.is_empty() && !sector.is_empty() { mapping.insert(symbol, sector); }
    }
    let mut totals = BTreeMap::<String, (usize, f64)>::new();
    for stock in stocks {
        let Some(sector) = mapping.get(&stock.symbol.to_ascii_uppercase()) else { continue; };
        let Some(ret) = stock.return6m else { continue; };
        let entry = totals.entry(sector.clone()).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += ret;
    }
    let mut result: Vec<SectorScore> = totals.into_iter().map(|(sector, (members, sum))| SectorScore {
        sector, members, average_return6m: sum / members as f64,
    }).collect();
    result.sort_by(|a, b| b.average_return6m.total_cmp(&a.average_return6m));
    Ok(result)
}

pub fn write_report(scores: &[SectorScore], report_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(report_dir)?;
    let mut writer = csv::Writer::from_path(report_dir.join("SECTOR_STRENGTH.csv"))?;
    writer.write_record(["Sector", "Mapped_Stocks_With_Data", "Average_Return_6M_Pct"])?;
    for score in scores {
        writer.write_record([score.sector.clone(), score.members.to_string(), format!("{:.2}", score.average_return6m * 100.0)])?;
    }
    writer.flush()?;
    Ok(())
}

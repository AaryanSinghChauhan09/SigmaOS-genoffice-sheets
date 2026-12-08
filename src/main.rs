#![forbid(unsafe_code)]
//! SigmaOS-genoffice-sheets — spreadsheet statistics CLI.
//!
//! Commands:
//!   stats <file.csv> [col]     per-column or single-column statistics
//!   range <name> <sheet> <r0> <r1> <c0> <c1>   print A1 notation + cell count
//!   cols <file.csv>            column count + header names

use genoffice_sheets::{ColumnStats, NamedRange};
use std::io::Write;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: genoffice-sheets stats <file.csv> [col] | range ... | cols <file.csv>");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "stats" => {
            let text = match std::fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Some(col) = args.get(2) {
                let c: usize = match col.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        eprintln!("bad column index: {col}");
                        return ExitCode::from(2);
                    }
                };
                match ColumnStats::from_csv(&text, c) {
                    Ok(s) => {
                        out(&format!(
                            "col={c} rows={} numeric={} sum={} min={:?} max={:?} mean={:?}",
                            s.rows, s.numeric, s.sum, s.min, s.max, s.mean
                        ));
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::FAILURE
                    }
                }
            } else {
                match ColumnStats::all_columns(&text) {
                    Ok(stats) => {
                        for (i, s) in stats.iter().enumerate() {
                            out(&format!(
                                "col{i}: rows={} numeric={} mean={:?} min={:?} max={:?}",
                                s.rows, s.numeric, s.mean, s.min, s.max
                            ));
                        }
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::FAILURE
                    }
                }
            }
        }
        "cols" => {
            let text = match std::fs::read_to_string(&args[1]) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match genoffice_sheets::parse_csv_rows(&text) {
                Ok(rows) => {
                    if let Some(header) = rows.first() {
                        for (i, name) in header.iter().enumerate() {
                            out(&format!("col{i}: {name}"));
                        }
                        out(&format!(
                            "columns={} data_rows={}",
                            header.len(),
                            rows.len() - 1
                        ));
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "range" => {
            if args.len() < 7 {
                eprintln!("usage: genoffice-sheets range <name> <sheet> <r0> <r1> <c0> <c1>");
                return ExitCode::from(2);
            }
            let nums: Vec<u32> = args[3..7].iter().filter_map(|s| s.parse().ok()).collect();
            if nums.len() != 4 {
                eprintln!("bad numeric args");
                return ExitCode::from(2);
            }
            let r = NamedRange::new(&args[1], &args[2], nums[0], nums[1], nums[2], nums[3]);
            out(&format!(
                "{} -> {} ({} cells)",
                r.name,
                r.a1_notation(),
                r.cell_count()
            ));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}

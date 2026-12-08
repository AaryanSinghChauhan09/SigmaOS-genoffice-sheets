#![forbid(unsafe_code)]
/// GenOffice Sheets: named range registry and column statistics engine.

#[derive(Debug, Clone)]
pub struct NamedRange {
    pub name: String,
    pub sheet: String,
    pub rows: (u32, u32),
    pub cols: (u32, u32),
}

impl NamedRange {
    pub fn new(name: &str, sheet: &str, r0: u32, r1: u32, c0: u32, c1: u32) -> Self {
        Self {
            name: name.into(),
            sheet: sheet.into(),
            rows: (r0, r1),
            cols: (c0, c1),
        }
    }

    pub fn cell_count(&self) -> u64 {
        (self.rows.1 - self.rows.0 + 1) as u64 * (self.cols.1 - self.cols.0 + 1) as u64
    }

    pub fn a1_notation(&self) -> String {
        fn col_name(c: u32) -> String {
            let mut s = String::new();
            let mut n = c;
            loop {
                s.insert(0, (b'A' + (n % 26) as u8) as char);
                if n < 26 {
                    break;
                }
                n = n / 26 - 1;
            }
            s
        }
        format!(
            "{}{}:{}{}",
            col_name(self.cols.0),
            self.rows.0 + 1,
            col_name(self.cols.1),
            self.rows.1 + 1
        )
    }
}

/// Column statistics over numeric CSV data.
#[derive(Debug, Clone, Default)]
pub struct ColumnStats {
    /// Rows examined.
    pub rows: u64,
    /// Numeric (non-empty) cells seen.
    pub numeric: u64,
    /// Sum of numeric values.
    pub sum: f64,
    /// Minimum numeric value.
    pub min: Option<f64>,
    /// Maximum numeric value.
    pub max: Option<f64>,
    /// Mean of numeric values.
    pub mean: Option<f64>,
}

impl ColumnStats {
    /// Compute stats for column `col` (0-based) across all CSV rows.
    /// The header row is skipped. Non-numeric cells are counted as text.
    pub fn from_csv(text: &str, col: usize) -> Result<Self, String> {
        let rows = parse_csv_rows(text)?;
        let mut stats = Self::default();
        for row in rows.iter().skip(1) {
            stats.rows += 1;
            let Some(cell) = row.get(col) else { continue };
            let cell = cell.trim();
            if cell.is_empty() {
                continue;
            }
            if let Ok(n) = cell.parse::<f64>() {
                stats.numeric += 1;
                stats.sum += n;
                stats.min = Some(stats.min.map_or(n, |m| m.min(n)));
                stats.max = Some(stats.max.map_or(n, |m| m.max(n)));
            }
        }
        stats.mean = if stats.numeric > 0 {
            Some(stats.sum / stats.numeric as f64)
        } else {
            None
        };
        Ok(stats)
    }

    /// Stats for every column, returned in column order.
    pub fn all_columns(text: &str) -> Result<Vec<ColumnStats>, String> {
        let rows = parse_csv_rows(text)?;
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut out = Vec::with_capacity(width);
        for c in 0..width {
            out.push(Self::from_csv(text, c)?);
        }
        Ok(out)
    }
}

/// Parse CSV rows (header + data). Quoted fields, `""` escapes, CRLF/LF.
pub fn parse_csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => row.push(std::mem::take(&mut field)),
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' if !in_quotes => {}
            _ => field.push(c),
        }
    }
    if in_quotes {
        return Err("unterminated quoted field".to_string());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_count_aaa() {
        let r = NamedRange::new("Sales", "Sheet1", 0, 9, 0, 3);
        assert_eq!(r.cell_count(), 40);
    }

    #[test]
    fn test_a1_notation_simple_aaa() {
        let r = NamedRange::new("Data", "Sheet1", 0, 4, 0, 1);
        assert_eq!(r.a1_notation(), "A1:B5");
    }

    #[test]
    fn test_single_cell_range_aaa() {
        let r = NamedRange::new("Cell", "Sheet1", 2, 2, 2, 2);
        assert_eq!(r.cell_count(), 1);
    }

    #[test]
    fn test_a1_col_c_aaa() {
        let r = NamedRange::new("R", "S", 0, 0, 2, 2);
        assert!(r.a1_notation().starts_with("C1"));
    }
}

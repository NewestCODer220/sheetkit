use anyhow::{Result, bail};
use comfy_table::{Cell, ContentArrangement, Table, presets::UTF8_FULL};

#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Empty,
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<CellValue>>,
}

impl TableData {
    pub fn validate(&self) -> Result<()> {
        if self.headers.is_empty() {
            bail!("the selected sheet has no columns");
        }
        if self.headers.iter().all(|header| header.trim().is_empty()) {
            bail!("the selected sheet has no non-empty column names");
        }
        if let Some((index, row)) = self
            .rows
            .iter()
            .enumerate()
            .find(|(_, row)| row.len() != self.headers.len())
        {
            bail!(
                "row {} has {} cells, but the header has {} columns",
                index + 2,
                row.len(),
                self.headers.len()
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SqlType {
    Boolean,
    Integer,
    Double,
    Text,
}

fn infer_sql_type(values: impl Iterator<Item = CellValue>) -> SqlType {
    let mut inferred = None;
    for value in values {
        let current = match value {
            CellValue::Empty => continue,
            CellValue::Boolean(_) => SqlType::Boolean,
            CellValue::Integer(_) => SqlType::Integer,
            CellValue::Float(_) => SqlType::Double,
            CellValue::Text(_) => SqlType::Text,
        };
        inferred = Some(match (inferred, current) {
            (None, value) => value,
            (Some(SqlType::Text), _) | (_, SqlType::Text) => SqlType::Text,
            (Some(SqlType::Double), _) | (_, SqlType::Double) => SqlType::Double,
            (Some(SqlType::Integer), SqlType::Boolean)
            | (Some(SqlType::Boolean), SqlType::Integer) => SqlType::Integer,
            (Some(value), _) => value,
        });
    }
    inferred.unwrap_or(SqlType::Text)
}

pub fn mysql_column_types(data: &TableData) -> Vec<&'static str> {
    (0..data.headers.len())
        .map(|column| {
            let ty = infer_sql_type(data.rows.iter().filter_map(|row| row.get(column).cloned()));
            match ty {
                SqlType::Boolean => "BOOLEAN",
                SqlType::Integer => "BIGINT",
                SqlType::Double => "DOUBLE",
                SqlType::Text => "TEXT",
            }
        })
        .collect()
}

pub fn format_preview(sheet_name: &str, data: &TableData, max_rows: usize) -> Result<String> {
    data.validate()?;
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(&data.headers);
    for row in data.rows.iter().take(max_rows) {
        table.add_row(row.iter().map(display_cell).collect::<Vec<_>>());
    }
    let shown = data.rows.len().min(max_rows);
    Ok(format!(
        "Sheet: {sheet_name} ({} columns, {} data rows; showing {shown})\n{table}",
        data.headers.len(),
        data.rows.len()
    ))
}

pub fn format_tables(tables: &[String]) -> Result<String> {
    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(["MySQL table"]);
    for name in tables {
        table.add_row([name]);
    }
    Ok(table.to_string())
}

fn display_cell(value: &CellValue) -> Cell {
    Cell::new(match value {
        CellValue::Empty => String::new(),
        CellValue::Text(value) => value.clone(),
        CellValue::Integer(value) => value.to_string(),
        CellValue::Float(value) => value.to_string(),
        CellValue::Boolean(value) => value.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_common_mysql_types_and_promotes_mixed_values() {
        let data = TableData {
            headers: vec!["number".into(), "mixed".into(), "empty".into()],
            rows: vec![
                vec![
                    CellValue::Integer(1),
                    CellValue::Integer(2),
                    CellValue::Empty,
                ],
                vec![
                    CellValue::Float(1.5),
                    CellValue::Text("two".into()),
                    CellValue::Empty,
                ],
            ],
        };
        assert_eq!(mysql_column_types(&data), ["DOUBLE", "TEXT", "TEXT"]);
    }

    #[test]
    fn rejects_rows_with_inconsistent_width() {
        let data = TableData {
            headers: vec!["a".into(), "b".into()],
            rows: vec![vec![CellValue::Integer(1)]],
        };
        assert!(data.validate().unwrap_err().to_string().contains("row 2"));
    }

    #[test]
    fn rejects_empty_sheets_and_blank_headers() {
        let empty = TableData::default();
        assert_eq!(
            empty.validate().unwrap_err().to_string(),
            "the selected sheet has no columns"
        );

        let blank_headers = TableData {
            headers: vec![" ".into(), "\t".into()],
            rows: Vec::new(),
        };
        assert_eq!(
            blank_headers.validate().unwrap_err().to_string(),
            "the selected sheet has no non-empty column names"
        );
    }

    #[test]
    fn infers_column_types_from_boolean_integer_and_empty_values() {
        let data = TableData {
            headers: vec!["count".into(), "enabled".into(), "notes".into()],
            rows: vec![
                vec![
                    CellValue::Boolean(true),
                    CellValue::Boolean(false),
                    CellValue::Empty,
                ],
                vec![CellValue::Integer(3), CellValue::Empty, CellValue::Empty],
            ],
        };

        assert_eq!(mysql_column_types(&data), ["BIGINT", "BOOLEAN", "TEXT"]);
    }
}

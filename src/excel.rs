use crate::transform::{CellValue, TableData};
use anyhow::{Context, Result, bail};
use calamine::{Data, Reader, Sheets, open_workbook_auto};
use rust_xlsxwriter::Workbook;
use std::path::Path;

pub struct WorkbookReader {
    workbook: Sheets<std::io::BufReader<std::fs::File>>,
}

pub fn read_workbook(path: &Path) -> Result<WorkbookReader> {
    let workbook = open_workbook_auto(path)
        .with_context(|| format!("failed to open spreadsheet {}", path.display()))?;
    Ok(WorkbookReader { workbook })
}

pub fn select_sheet(workbook: &WorkbookReader, requested: Option<&str>) -> Result<String> {
    let names = workbook.workbook.sheet_names();
    if names.is_empty() {
        bail!("workbook contains no sheets");
    }
    match requested {
        Some(name) if names.iter().any(|candidate| candidate == name) => Ok(name.to_owned()),
        Some(name) => bail!(
            "sheet `{name}` not found; available sheets: {}",
            names.join(", ")
        ),
        None => Ok(names[0].clone()),
    }
}

impl WorkbookReader {
    pub fn sheet_names(&self) -> Vec<String> {
        self.workbook.sheet_names()
    }

    pub fn read_sheet(&mut self, sheet_name: &str) -> Result<TableData> {
        let range = self
            .workbook
            .worksheet_range(sheet_name)
            .with_context(|| format!("failed to read sheet `{sheet_name}`"))?;
        let mut rows = range.rows();
        let Some(header_row) = rows.next() else {
            bail!("sheet `{sheet_name}` is empty");
        };
        let headers = header_row
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let value = cell_to_value(value);
                match value {
                    CellValue::Empty => format!("column_{}", index + 1),
                    CellValue::Text(value) if value.trim().is_empty() => {
                        format!("column_{}", index + 1)
                    }
                    CellValue::Text(value) => value,
                    CellValue::Integer(value) => value.to_string(),
                    CellValue::Float(value) => value.to_string(),
                    CellValue::Boolean(value) => value.to_string(),
                }
            })
            .collect::<Vec<_>>();
        let data = TableData {
            headers,
            rows: rows
                .map(|row| row.iter().map(cell_to_value).collect())
                .collect(),
        };
        data.validate()?;
        Ok(data)
    }
}

fn cell_to_value(value: &Data) -> CellValue {
    match value {
        Data::Empty => CellValue::Empty,
        Data::String(value) => CellValue::Text(value.clone()),
        Data::Int(value) => CellValue::Integer(*value),
        Data::Float(value)
            if value.is_finite()
                && value.fract() == 0.0
                && *value >= -9_223_372_036_854_775_808.0
                && *value < 9_223_372_036_854_775_808.0 =>
        {
            CellValue::Integer(*value as i64)
        }
        Data::Float(value) => CellValue::Float(*value),
        Data::Bool(value) => CellValue::Boolean(*value),
        other => CellValue::Text(other.to_string()),
    }
}

pub fn write_workbook(path: &Path, data: &TableData) -> Result<()> {
    data.validate()?;
    if path.extension().and_then(|extension| extension.to_str()) != Some("xlsx") {
        bail!("export destination must use the .xlsx extension");
    }
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("Export")?;

    for (column, header) in data.headers.iter().enumerate() {
        worksheet.write_string(0, column as u16, header)?;
    }
    for (row_index, row) in data.rows.iter().enumerate() {
        for (column_index, value) in row.iter().enumerate() {
            let row = u32::try_from(row_index + 1).context("workbook exceeds Excel row limit")?;
            let column =
                u16::try_from(column_index).context("workbook exceeds Excel column limit")?;
            match value {
                CellValue::Empty => {}
                CellValue::Text(value) => {
                    worksheet.write_string(row, column, value)?;
                }
                CellValue::Integer(value) if value.unsigned_abs() > 999_999_999_999_999 => {
                    worksheet.write_string(row, column, value.to_string())?;
                }
                CellValue::Integer(value) => {
                    worksheet.write_number(row, column, *value as f64)?;
                }
                CellValue::Float(value) => {
                    worksheet.write_number(row, column, *value)?;
                }
                CellValue::Boolean(value) => {
                    worksheet.write_boolean(row, column, *value)?;
                }
            }
        }
    }
    workbook
        .save(path)
        .with_context(|| format!("failed to write workbook {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn xlsx_write_and_read_preserves_supported_cell_types() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("sheetkit-{nonce}.xlsx"));
        let expected = TableData {
            headers: vec![
                "name".into(),
                "count".into(),
                "active".into(),
                "blank".into(),
            ],
            rows: vec![vec![
                CellValue::Text("Ada".into()),
                CellValue::Integer(37),
                CellValue::Boolean(true),
                CellValue::Empty,
            ]],
        };

        write_workbook(&path, &expected).unwrap();
        let mut workbook = read_workbook(&path).unwrap();
        let sheet = select_sheet(&workbook, None).unwrap();
        let actual = workbook.read_sheet(&sheet).unwrap();
        std::fs::remove_file(path).unwrap();

        assert_eq!(actual, expected);
    }
}

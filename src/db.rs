use crate::transform::{CellValue, TableData, mysql_column_types};
use anyhow::{Context, Result, bail};
use mysql::prelude::Queryable;
use mysql::{OptsBuilder, Params, Pool, PooledConn, Row, Value};
use std::env;

pub fn connect() -> Result<PooledConn> {
    let host = required_setting("MYSQL_HOST")?;
    let port = env::var("MYSQL_PORT")
        .unwrap_or_else(|_| "3306".to_owned())
        .parse::<u16>()
        .context("MYSQL_PORT must be a valid TCP port")?;
    let user = required_setting("MYSQL_USER")?;
    let password = env::var("MYSQL_PASSWORD").unwrap_or_default();
    let database = required_setting("MYSQL_DB")?;
    let options = OptsBuilder::default()
        .ip_or_hostname(Some(host))
        .tcp_port(port)
        .user(Some(user))
        .pass(Some(password))
        .db_name(Some(database));
    Pool::new(options)
        .context("failed to initialize MySQL connection pool")?
        .get_conn()
        .context("failed to connect to MySQL; check MYSQL_* settings and server availability")
}

fn required_setting(name: &str) -> Result<String> {
    env::var(name).with_context(|| format!("missing required environment variable {name}"))
}

pub fn list_tables(connection: &mut PooledConn) -> Result<Vec<String>> {
    connection
        .query("SHOW TABLES")
        .context("failed to list MySQL tables")
}

pub fn import_table(
    connection: &mut PooledConn,
    table_name: &str,
    data: &TableData,
    replace: bool,
) -> Result<usize> {
    data.validate()?;
    let table = quote_identifier(table_name)?;
    let columns = data
        .headers
        .iter()
        .map(|name| quote_identifier(name))
        .collect::<Result<Vec<_>>>()?;
    let types = mysql_column_types(data);
    if replace {
        connection
            .query_drop(format!("DROP TABLE IF EXISTS {table}"))
            .with_context(|| format!("failed to replace table `{table_name}`"))?;
    }
    let definitions = columns
        .iter()
        .zip(types.iter())
        .map(|(column, ty)| format!("{column} {ty} NULL"))
        .collect::<Vec<_>>()
        .join(", ");
    connection
        .query_drop(format!("CREATE TABLE {table} ({definitions})"))
        .with_context(|| format!("failed to create table `{table_name}`"))?;

    if data.rows.is_empty() {
        return Ok(0);
    }
    let placeholders = vec!["?"; data.headers.len()].join(", ");
    let insert = format!(
        "INSERT INTO {table} ({}) VALUES ({placeholders})",
        columns.join(", ")
    );
    let mut transaction = connection
        .start_transaction(mysql::TxOpts::default())
        .context("failed to start import transaction")?;
    for row in &data.rows {
        let params = Params::Positional(row.iter().map(to_mysql_value).collect());
        transaction
            .exec_drop(&insert, params)
            .with_context(|| format!("failed to insert row into `{table_name}`"))?;
    }
    transaction
        .commit()
        .context("failed to commit imported rows")?;
    Ok(data.rows.len())
}

pub fn export_table(connection: &mut PooledConn, table_name: &str) -> Result<TableData> {
    let table = quote_identifier(table_name)?;
    let mut result = connection
        .query_iter(format!("SELECT * FROM {table}"))
        .with_context(|| format!("failed to read table `{table_name}`"))?;
    let headers = result
        .columns()
        .as_ref()
        .iter()
        .map(|column| column.name_str().to_string())
        .collect::<Vec<_>>();
    if headers.is_empty() {
        bail!("table `{table_name}` has no columns");
    }
    let rows = result
        .by_ref()
        .map(|row| row.map_err(anyhow::Error::from))
        .map(|row| {
            row.map(|row: Row| {
                (0..headers.len())
                    .map(|index| {
                        row.as_ref(index)
                            .map(mysql_to_cell)
                            .unwrap_or(CellValue::Empty)
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(TableData { headers, rows })
}

fn quote_identifier(identifier: &str) -> Result<String> {
    if identifier.is_empty() || identifier.contains('\0') {
        bail!("MySQL identifiers must not be empty or contain NUL bytes");
    }
    Ok(format!("`{}`", identifier.replace('`', "``")))
}

fn to_mysql_value(value: &CellValue) -> Value {
    match value {
        CellValue::Empty => Value::NULL,
        CellValue::Text(value) => Value::Bytes(value.as_bytes().to_vec()),
        CellValue::Integer(value) => Value::Int(*value),
        CellValue::Float(value) => Value::Double(*value),
        CellValue::Boolean(value) => Value::Int(i64::from(*value)),
    }
}

fn mysql_to_cell(value: &Value) -> CellValue {
    match value {
        Value::NULL => CellValue::Empty,
        Value::Int(value) => CellValue::Integer(*value),
        Value::UInt(value) => i64::try_from(*value)
            .map(CellValue::Integer)
            .unwrap_or_else(|_| CellValue::Text(value.to_string())),
        Value::Float(value) => CellValue::Float(f64::from(*value)),
        Value::Double(value) => CellValue::Float(*value),
        Value::Bytes(value) => CellValue::Text(String::from_utf8_lossy(value).into_owned()),
        Value::Date(year, month, day, hour, minute, second, micros) => {
            let mut date = format!("{year:04}-{month:02}-{day:02}");
            if *hour != 0 || *minute != 0 || *second != 0 || *micros != 0 {
                date.push_str(&format!(" {hour:02}:{minute:02}:{second:02}"));
                if *micros != 0 {
                    date.push_str(&format!(".{micros:06}"));
                }
            }
            CellValue::Text(date)
        }
        Value::Time(negative, days, hours, minutes, seconds, micros) => {
            let sign = if *negative { "-" } else { "" };
            let total_hours = days * 24 + u32::from(*hours);
            let mut time = format!("{sign}{total_hours:02}:{minutes:02}:{seconds:02}");
            if *micros != 0 {
                time.push_str(&format!(".{micros:06}"));
            }
            CellValue::Text(time)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_identifiers_without_allowing_sql_structure() {
        assert_eq!(
            quote_identifier("students`data").unwrap(),
            "`students``data`"
        );
        assert!(quote_identifier("").is_err());
        assert!(quote_identifier("has\0nul").is_err());
    }
}

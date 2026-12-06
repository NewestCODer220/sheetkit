mod cli;
mod db;
mod excel;
mod transform;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Command};
use std::path::Path;

fn main() -> Result<()> {
    load_dotenv()?;
    let cli = Cli::parse();

    match cli.command {
        Command::Inspect { file, sheet, rows } => {
            let mut workbook = excel::read_workbook(&file)?;
            let sheet = excel::select_sheet(&workbook, sheet.as_deref())?;
            println!("Sheets: {}", workbook.sheet_names().join(", "));
            let preview = workbook.read_sheet(&sheet)?;
            println!("{}", transform::format_preview(&sheet, &preview, rows)?);
        }
        Command::Import {
            file,
            sheet,
            table,
            replace,
        } => {
            let mut workbook = excel::read_workbook(&file)?;
            let sheet = excel::select_sheet(&workbook, sheet.as_deref())?;
            let data = workbook.read_sheet(&sheet)?;
            let mut connection = db::connect()?;
            let inserted = db::import_table(&mut connection, &table, &data, replace)?;
            println!("Imported {inserted} rows into `{table}`.");
        }
        Command::Export { table, output } => {
            let mut connection = db::connect()?;
            let data = db::export_table(&mut connection, &table)?;
            excel::write_workbook(&output, &data)?;
            println!("Exported {} rows to {}.", data.rows.len(), output.display());
        }
        Command::Tables => {
            let mut connection = db::connect()?;
            let tables = db::list_tables(&mut connection)?;
            println!("{}", transform::format_tables(&tables)?);
        }
    }

    Ok(())
}

fn load_dotenv() -> Result<()> {
    if Path::new(".env").exists() {
        dotenvy::dotenv().context("failed to load .env")?;
    }
    Ok(())
}

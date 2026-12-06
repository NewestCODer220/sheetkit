use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "sheetkit",
    version,
    about = "Inspect spreadsheets and move data between Excel files and MySQL"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show a spreadsheet's sheets, dimensions, and a row preview.
    Inspect {
        /// Spreadsheet to inspect (.xlsx, .xls, or .ods).
        file: PathBuf,
        /// Sheet to preview; defaults to the first sheet.
        #[arg(long)]
        sheet: Option<String>,
        /// Number of data rows to display.
        #[arg(long, default_value_t = 10)]
        rows: usize,
    },
    /// Import a spreadsheet sheet into a new MySQL table.
    Import {
        /// Spreadsheet to import (.xlsx, .xls, or .ods).
        file: PathBuf,
        /// Sheet to import; defaults to the first sheet.
        #[arg(long)]
        sheet: Option<String>,
        /// Destination MySQL table.
        #[arg(long)]
        table: String,
        /// Drop an existing table with this name before importing.
        #[arg(long)]
        replace: bool,
    },
    /// Export a MySQL table to an .xlsx workbook.
    Export {
        /// Source MySQL table.
        #[arg(long)]
        table: String,
        /// Destination .xlsx file.
        #[arg(long)]
        output: PathBuf,
    },
    /// List tables in the configured MySQL database.
    Tables,
}

# sheetkit

`sheetkit` is a Rust command-line bridge for inspecting Excel-compatible
spreadsheets and moving tabular data between spreadsheets and MySQL.

## Requirements

- Rust stable (edition 2024)
- MySQL Server for the `import`, `export`, and `tables` commands

## Setup

Copy `.env.example` to `.env` and set `MYSQL_HOST`, `MYSQL_PORT`,
`MYSQL_USER`, `MYSQL_PASSWORD`, and `MYSQL_DB`. The `.env` file is optional for
`inspect`; database commands require the settings. You can also provide them
through the process environment.

```powershell
Copy-Item .env.example .env
cargo build --release
```

## Commands

Preview the first sheet (or select one by name):

```text
sheetkit inspect workbook.xlsx
sheetkit inspect workbook.ods --sheet Students --rows 20
```

Import a sheet into a newly created MySQL table. Existing tables are preserved
unless `--replace` is explicitly supplied:

```text
sheetkit import workbook.xlsx --sheet Students --table students
sheetkit import workbook.xlsx --table students --replace
```

Export a MySQL table to a new `.xlsx` file, or list tables in the configured
database:

```text
sheetkit export --table students --output students.xlsx
sheetkit tables
```

The first row of an imported sheet is treated as column names. Empty column
names are assigned names such as `column_2`; duplicate names are left for
MySQL to reject with an actionable error. Imported MySQL column types are
inferred from cell values (`BOOLEAN`, `BIGINT`, `DOUBLE`, or `TEXT`). Dates and
other spreadsheet types not represented natively are imported as text.

## Development

```text
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

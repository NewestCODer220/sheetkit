# PLAN.md — sheetkit (Rust Excel ↔ MySQL CLI Bridge)

## 1. Crate Stack (`Cargo.toml`)
- `clap` (with `derive` feature): Declarative subcommands (`inspect`, `import`, `export`, `tables`) and flags.
- `calamine`: Pure-Rust reader for `.xlsx`, `.xls`, and `.ods` spreadsheets.
- `rust_xlsxwriter`: Pure-Rust writer for generating `.xlsx` workbooks.
- `mysql`: Pure-Rust synchronous MySQL driver (connects to the same local MySQL Server as MySQL Workbench).
- `dotenvy`: Loads `MYSQL_HOST`, `MYSQL_PORT`, `MYSQL_USER`, `MYSQL_PASSWORD`, and `MYSQL_DB` from a local `.env` file without hardcoding secrets.
- `comfy-table`: Formats sheet previews, column stats, and MySQL table summaries into clean terminal tables.
- `anyhow`: Ergonomic error propagation with clear, human-readable CLI error messages.

## 2. Project Structure
```text
sheetkit/
├── .github/workflows/ci.yml   # Automated cargo test, fmt, and clippy on push to main
├── .env.example               # Template for MySQL credentials (committed; .env is gitignored)
├── .gitignore                 # Ignores /target, .env, and temporary test output files
├── Cargo.toml
├── PLAN.md                    # Initial architecture blueprint
├── AGENTS.md                  # Forward-looking instructions & rules for AI agents
├── AI_USAGE.md                # Honest retrospective log of AI usage, bugs caught, and fixes
├── README.md                  # Installation, setup, usage, and concrete CLI examples
└── src/
    ├── main.rs                # Entry point: loads .env, parses CLI, dispatches commands
    ├── cli.rs                 # clap Parser and Subcommand definitions
    ├── excel.rs               # Reads .xlsx via calamine and writes .xlsx via rust_xlsxwriter
    ├── transform.rs           # Pure logic: column stats, SQL type inference, SQL DDL/DML builders
    └── db.rs                  # MySQL connection wrapper (create table, batch insert, query, list tables)
# AI usage log

This log records AI-assisted work as it happens; it is not a claim that the
project has undergone a comprehensive review.

## Initial implementation

- Added the initial command-line, spreadsheet, transformation, and MySQL
  modules based on `PLAN.md`.
- Added focused unit tests for basic type inference, row shape validation,
  MySQL identifier quoting, and XLSX read/write round-tripping.
- The initial Calamine 0.26 dependency did not compile with the resolved Zip
  2.x API; upgraded to Calamine 0.35 and verified the current dependency set
  with tests and Clippy.

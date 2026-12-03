# Tsuki Sheets: feature parity matrix vs Microsoft Excel 365

Status: DRAFT, 2026-12-03. Evidence levels: **V** verified by Tsuki (test or CI run linked), **U** claimed by upstream GridCraft docs and not yet independently verified, **N** not implemented / known gap, **?** unknown.
No single "percent similar to Excel" is given on purpose. Upstream's own estimates (docs/target-app-parity.md, 2026-11-18, reviewed 2026-10-11) are quoted below as upstream claims only.

## Upstream claims (U)
| Measure | Upstream value | Kind |
|---|---|---|
| Ribbon/menu catalog ids registered | 281 / 296 | upstream script, not re-run by us |
| Functions registered vs Microsoft's list | 514 / 523 by name; 505 / 523 do real work | upstream |
| "Ready for real work" | about 50% (estimate) | upstream estimate |
| Stage | alpha | upstream |

## Verified by Tsuki
| Area | Item | Evidence level | Evidence |
|---|---|---|---|
| Build | Windows x64 release build of unmodified 0.20.0 compiles | V | CI run 47006440053 |
| Build | Upstream gate (fmt, 5263 tests) on Tsuki main | V | CI run 47053516138 |
| Calc | SORT/SORTBY order text with Excel collation (de-DE fixture) | V | fixtures run on tsuki/fix-890; PR #3458 upstream, not yet merged upstream |
| Calc | Implicit intersection on legacy formulas (fixture gc_implicit_intersection) | V | 5/5 expected values match |
| Calc | Formula whitespace, spill single, SUMPRODUCT(IF) dynamic array, table FILTER, CR in text (5 fixtures) | V | all formulas match Excel cached values |
| Calc | TEXT() with German format codes; CELL() with German info types | N | 13 of 14 formulas wrong (fixtures gc_text_codes_de, gc_cell_info_de) |
| Calc | Text-to-number/date coercion with a non-en-US region | ? | fixtures assume de-DE; region support exists in crates/core/src/region.rs; not yet tested with region set |
| File | Round trip of the 19 public fixtures (package validation, sheets, values, formulas, numFmts, merges, names, tables, CF, validation, charts, comments, links, pivots) | V | 0 differences, 0 failures |
| File | Opens in real Excel without repair prompt | ? | no Excel available to Tsuki; upstream has a Windows COM script (packaging/windows/excel-open-check) |
| UI | Launch, ribbon, grid, dialogs on Windows | ? | no Windows machine; never launched by Tsuki |
| Brand | Name, icon, About page credit | V (source) | CI gate pass; not seen on screen yet |

## Spec sections not yet started by Tsuki
Tsuki Query (Power Query alternative), data model/measures, VBA runtime, scripting API, workbook health check/compare/dependency explorer/dashboard builder, optional AI assistance, installer rebrand (MSI strings), ARM64 package, localization of Arabic UI, performance benchmark runs, security review, user/developer guides. Upstream may already cover parts (e.g. DAX engine crate, MCP server); Tsuki has not audited them.

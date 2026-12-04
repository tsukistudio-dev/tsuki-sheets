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
| UI | Arabic interface language (`ar`) and an interface mirrored for it | V (desktop) | catalog passes the gate; seen on a real Windows desktop with every bar mirrored: title bar, ribbon, formula bar, sheet tab strip, status bar (runs 47274681201 before the fix, 47276950278 after it); the Format Cells and Name Manager dialogs on the same desktop (47279085214). The first desktop capture showed only the title bar and ribbon mirrored, because the bars read egui's style flag and it does not reach them; the fix made every bar follow the frame's language. Not reviewed by a native speaker |
| UI | Sheet-level right-to-left (View > Sheet Right-to-Left) | V | upstream tests `right_to_left::column_a_is_drawn_on_the_right_and_clicks_hit_the_mirrored_cells`, `left_and_right_arrows_follow_the_screen` |
| UI | Arabic-Indic digits, IME input | ? | not implemented or tested |

## Spec sections not yet started by Tsuki
Tsuki Query (Power Query alternative), data model/measures, VBA runtime, scripting API, workbook health check/compare/dependency explorer/dashboard builder, optional AI assistance, security review, user/developer guides. Upstream may already cover parts (e.g. DAX engine crate, MCP server); Tsuki has not audited them.

## Evidence: performance benchmark (verified, CI run 47059063310)

`cargo xtask bench` on a GitHub Actions Linux runner (Xeon 6975P-C, 4 vCPU, 15 GB). 100000 rows, 7 reps, median. Upstream baseline file absent, so this is one data point, not a comparison with Excel.

| scenario | median |
|---|---|
| edit under 100000-deep running sum | 186 ms |
| edit read by 100000 formulas | 147 ms |
| edit under 100 SUMIFS over 100000 rows | 628 ms |
| edit under 100 XLOOKUPs over 100000 rows | 294 ms |
| enter 100000 formulas in one paste | 613 ms |
| full recalc, 300000 formulas | 785 ms |
| sort 100000 rows x 3 cols | 92.7 ms |
| save 100000-row model as XLSX | 532 ms |
| open the model from XLSX (with recalc) | 2062 ms |

No Excel timing was measured, so no speed comparison is claimed.

## Evidence: packaging (verified in CI, not installed)

MSI and portable zip build for Windows x64 and ARM64 (run 47071382215, release v0.1.0-alpha.2). The installer policy check passes. Never installed or launched on Windows; unsigned.

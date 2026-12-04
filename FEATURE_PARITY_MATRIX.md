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
| Calc | TEXT() with German format codes; CELL() with German info types | V | with `TSUKI_REGION=de-DE` both fixtures check clean, 0 mismatched cells, against the values Excel saved (fixtures run 47274015680); read by an en-US session gc_text_codes_de mismatches 7 cells, which is the expected region difference |
| Calc | Text-to-number/date coercion with a non-en-US region | V | with `TSUKI_REGION=de-DE` the three region fixtures gc_coerce_de, gc_probe_dates_de and gc_sort_collation check clean, 0 mismatched cells (fixtures run 47274015680) |
| File | Round trip of the 19 public fixtures (package validation, sheets, values, formulas, numFmts, merges, names, tables, CF, validation, charts, comments, links, pivots) | V | 0 differences, 0 failures |
| File | Opens in real Excel without repair prompt | ? | no Excel available to Tsuki; upstream has a Windows COM script (packaging/windows/excel-open-check) |
| UI | Launch, ribbon, grid, dialogs on Windows | V | alpha.5 installed silently and launched on windows-latest x64 (run 47273947688: MSI exit 0, files present, portable exe showing Book1 alive 20 s, desktop capture inspected) and on windows-11-arm (run 47273950929: GUI alive 25 s, 1040x736 capture inspected); dialogs opened, captured and cancelled on a real desktop (run 47279085214) |
| Brand | Name, icon, About page credit | V (source) | CI gate pass; not seen on screen yet |
| UI | Arabic interface language (`ar`) and an interface mirrored for it | V (desktop) | catalog passes the gate; seen on a real Windows desktop with every bar mirrored: title bar, ribbon, formula bar, sheet tab strip, status bar (runs 47274681201 before the fix, 47276950278 after it); the Format Cells dialog fully mirrored on the same desktop (47279085214), with format codes left in invariant English. The first desktop capture showed only the title bar and ribbon mirrored, because the bars read egui's style flag and it does not reach them; the fix made every bar follow the frame's language. The Name Manager's New/Edit/Delete row was still at the left in that capture; after the bounded-width fix (d230019a) the row starts at the right edge in the order New, Edit, Delete, confirmed on a real Windows desktop (Arabic desktop run 47297465298, package from run 47295224789) and in the offscreen Arabic render (47293714735), with the English dialog unchanged (47295430861). Only the Number tab of Format Cells has been seen on a desktop; the other tabs are offscreen renders. Not reviewed by a native speaker |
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

MSI and portable zip build for Windows x64 and ARM64 (release v0.1.0-alpha.5, package run 47271725954, checksums re-verified after download). The installer policy check passes. Installed and launched on Windows: silent MSI install, upgrade over alpha.4 with RemoveExistingProducts, uninstall, and the portable exe (runs 47273943691, 47273947688); ARM64 build launched on windows-11-arm (47273950929). Still unsigned, so Windows shows an unknown-publisher warning.

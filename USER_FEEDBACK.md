# USER_FEEDBACK.md (Tsuki Sheets)

Status legend: Reproduced / Not reproduced / Not yet tested. Nothing is marked fixed without a verification result.
Baseline: upstream a4d025e (0.20.0). Upstream tracker had 1443 open issues on 2026-12-03; only the entries below are triaged so far.

| ID | Title | Source | Reported version | Date | Severity | Expected Excel behavior | Reported GridCraft behavior | In baseline? | Proposed solution | Regression test | Status | Verification |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| UF-001 | Real-world corpus run: 663 workbooks vs formula oracle, round trip, Excel open | https://github.com/storytold/gridcraft/issues/891 | 0.5.0 / 0.6.1 | 2026-10-13 | P0/P1 | 100% matching values; Excel opens saved files | 87.7% of 1,382,512 comparable formula cells identical; external links unevaluated; .xlsm content type bug (fixed 0.6.1); `[@col]` shorthand (#864, fixed #869); Normal font replaced (#805, fixed #823); implicit intersection (#410); locale coercion (#889); SORT collation (#890) | Not yet tested | Re-run on baseline with fixtures from https://github.com/KNUFFIXX/artcraft-fixtures | `tsuki-fixtures.yml` clones https://github.com/KNUFFIXX/artcraft-fixtures and runs `gridcraft-cli check` on every workbook (formula cells vs the values Excel saved, plus a round-trip comparison) | Reproduced on the public fixtures | 2026-12-04, run 47274015680, all 19 public workbooks from the #891 run: en-US 18 of 19 check clean with 0 mismatched cells and no round-trip difference; the 19th, gc_text_codes_de, is a German-coded TEXT() fixture and mismatches 7 cells in an en-US session. With TSUKI_REGION=de-DE all five German files check clean. The 663-workbook corpus and its formula oracle are not public, so the 87.7% figure cannot be re-measured here; what is re-measured is every fixture extracted from that run. |
| UF-002 | Font rendering without antialiasing; default grid 80% of Excel size | https://github.com/storytold/gridcraft/issues/2099 | unknown | 2026-10-21 | P1 | Antialiased text; Excel 80% zoom equals GridCraft 100% | Aliased text, grid larger | Not reproduced | Compare the rasteriser and the default cell size against Excel | visual test at 100/125/150/200% | Not reproduced on this build; nothing changed | 2026-12-06: in an offscreen render of a real workbook (run 47611214442) the title glyphs hold 46 distinct mid-grey levels, so the text is antialiased; aliased text does not reproduce. The default cell is 64 px wide and 20 px tall (`DEFAULT_COL_WIDTH`, `DEFAULT_ROW_HEIGHT`, crates/model/src/sheet.rs), which is Excel's default at 96 DPI: 8.43 characters of the default font and 15 points (https://support.microsoft.com/en-us/excel/change-the-column-width-and-row-height). The earlier "80% of Excel" note came from a render of a workbook that carries its own column widths, so it did not measure the defaults; it is withdrawn. Display scaling is covered too: renders of the same sheet at 100, 125, 150 and 200 percent (run 47619637417) each hold 156 to 159 distinct mid-grey levels inside the text, and the image grows exactly 1280x800, 1600x1000, 1920x1200, 2560x1600, so the interface is drawn at the higher pixel density instead of being stretched. The report is not reproduced at any of the four scales; a screenshot from the reporter with their own display scaling and zoom would be the only way to go further. |
| UF-003 | Excel reports repair of /xl/styles.xml after GridCraft open+save | https://github.com/storytold/gridcraft/issues/2630 | unknown | 2026-10-26 | P0 | File opens with no repair prompt | Repair prompt, styles.xml format records repaired | Issue closed upstream 2026-11-03 | Verify fix, add round-trip test | `styles_xml_passes_the_checks_excel_repairs_a_file_for` (crates/xlsx/src/tests/roundtrip.rs) | Fixed upstream, writer checked | 2026-12-04: for a workbook with five styles and two named styles, the written styles.xml declares the number of records it holds, every `xf` index names a record that exists, the two required fills come first, each custom format code has one id, and the parts come in schema order; the styles read back equal. Test passes locally with the other 56 round-trip tests. Not opened in Excel itself, so the repair prompt itself is unconfirmed either way. |
| UF-004 | Excel graphics not recognised / distorted / placeholders | https://github.com/storytold/gridcraft/issues/3847 | unknown (Windows 11) | 2026-11-12 | P1 | All shapes/pictures preserved | Only some graphics load, distorted | Reproduced (GIF pictures drawn as placeholders) | Draw every picture format the reader stores | `a_gif_picture_is_drawn_not_a_placeholder` | Fixed for GIF pictures; distortion not reproduced | 2026-12-06: fixture obtained (the reporter's own workbook, both files are public attachments in the issue: https://github.com/user-attachments/files/34761416/blueshiftdrum.shop.xlsx and .../34761415/blueshiftdrum.shop_gridcraft.xlsx). It has 16 drawing parts, 256 pictures and 201 media parts: 154 JPEG, 27 PNG, 20 GIF. The image crate was built with png and jpeg only, so every GIF decoded to nothing and was drawn as the empty placeholder; two of them are on the first sheet. Offscreen renders of the file: run 47609557945 (before, both GIFs grey blocks) and 47611214442 (after, both logos drawn). Picture geometry is preserved on save: of the 180 pictures matched by media bytes, every one keeps the same pixel size, and one-cell anchors are rewritten as two-cell anchors with the same geometry. Still open: the theme image relationship part `xl/theme/_rels/theme1.xml.rels` and its image are dropped on save, because the theme is rewritten from the model, which keeps colours and fonts only; not shown to affect this workbook. The reported distortion is not reproduced in the offscreen render. |
| UF-005 | Implicit intersection becomes spill | https://github.com/storytold/gridcraft/issues/410 (cited in #891) | 0.5.0 | 2026-10 | P0 | Legacy formulas keep @ semantics | #SPILL! in 242 cells of one workbook | Not yet tested | Preserve legacy flag, implicit intersection | `implicit_intersection_is_written_as_legacy_or_single`, `legacy_and_dynamic_formulas_keep_their_kind`, `xls_formulas_calculate_with_legacy_implicit_intersection` | Reader and writer covered; the 0.5.0 workbook not reproduced | 2026-12-04: the reader rewrites a legacy formula to its legacy reading (`apply_legacy` in crates/xlsx/src/read.rs for xlsx and xls.rs for .xls), so evaluation gets the intersected value, and the writer saves it as legacy; tests cover both directions and the evaluation. The 242-cell workbook from the report is not available, so that file is untested. |

## Fixture run results (unmodified upstream 0.20.0 CLI, Linux CI, 2026-12-03)

Run: https://github.com/tsukistudio-dev/tsuki-sheets/actions/runs/47041345650 (calc oracle + round trip) and .../47043293023 (computed values). Fixtures: https://github.com/KNUFFIXX/artcraft-fixtures (MIT OR Apache-2.0).

| Fixture | Related issue | Result on baseline |
|---|---|---|
| gc_text_codes_de | #889 (TEXT with German format codes) | REPRODUCED: 7 of 7 formulas differ from Excel's cached values |
| gc_cell_info_de | #889 (CELL German info types) | REPRODUCED: 6 of 7 differ |
| gc_sort_collation | #890 | REPRODUCED: SORT/SORTBY order by code point; Excel (de-DE) order differs (`_x`,1,10,2,a c,ab,AB,a-b,...) |
| gc_coerce_de, gc_probe_dates_de | #889 | Output differs from the de-DE Excel expectation (e.g. "107,689"*1 gives 107689, German dates give #VALUE!). These fixtures assume a German regional setting; whether the app has a regional-setting switch to test against is NOT yet checked, so not counted as a confirmed bug |
| gc_implicit_intersection | #410 | NOT reproduced: H9=450, I9=1800, J9=901, K9=5500, L9=900 match the fixture's expected values |
| gc_scoped_names | #410 | Calc sheet values match expected (H9=450, I9=900); Other sheet not inspected yet |
| gc_formula_whitespace, gc_spill_single, gc_sumproduct_if_da, gc_table_filter_da, gc_text_cr | #1490/#1491/#64/..., #1488 | NOT reproduced: all formulas match cached Excel values, no round trip differences |
| all 19 files | | 0 round trip failures, 0 files failed to open |

Not yet examined: gc_table_thisrow (needs Excel to test), gc_normal_font_*, gc_shared_image, gc_legacy_to_array*, gc_table_header_newline (round trip comparison of styles/XML not yet done).

Update 2026-12-03 (later): #890 fixed on Tsuki main by selectively integrating upstream PR #3458 (verified: gc_sort_collation output equals the German Excel order). #889 coercion fixtures need the app's regional setting (crates/core/src/region.rs) set to de-DE; the default en-US results (e.g. "107,689"*1 = 107689) are correct for en-US, so that part is still "not tested under de-DE". TEXT() German format codes were fixed later that day (see "Update: TEXT() with German format codes" below), and CELL()'s German info types after that (see "Update: CELL() with German info types"); both pass the de-DE fixture run.

## Additional fixture results (headless, CI run 47043293023 artifacts)

Checked against the expectation text embedded in each fixture, values only (no Excel run by Tsuki):
- gc_table_thisrow: D2 = 2.5 as expected; all Total/Share cells filled. Not reproduced as a calculation bug. Whether Excel opens the saved file cleanly was not tested (no Excel).
- gc_table_header_newline: LEN of the two header cells = 16 and 11 as expected. Not reproduced for the value. The saved-XML table header check is not done.
- gc_legacy_to_array_small: all 25 formula cells computed with plausible values. No Excel oracle exists in the fixture, so correctness is not claimed.
Still untested: normal-font fixtures (needs styles.xml diff), shared image, fonts/antialiasing (#2099), graphics (#3847).

## Normal font round trip (headless XML diff, original vs saved file)

gc_normal_font_aptos and gc_normal_font_arial10: the Normal font name and size are preserved after save (Aptos Narrow 11, Arial 10). The saved file adds a theme colour and family to the font and writes `<sheetFormatPr defaultRowHeight="15"/>` for both, including the Arial 10 case. Whether Excel then shows a different default row height than for the original file was not tested (no Excel, no Windows rendering). Recorded as an observation, not a confirmed bug. Fonts and antialiasing rendering (#2099) remain untested.

## TEXT()/CELL() with German format codes: code-level finding

A case-insensitive search of crates/ and apps/ for the German year code finds it in no Rust file, including the format parser (crates/numfmt/src). So TEXT() does not understand locale-specific format letters (T, M, J; decimal comma) at all. This matches the reproduced fixture results (gc_text_codes_de 7/7 wrong). Fixing it needs a locale input for TEXT() that the engine does not currently have; the file itself does not record the locale (Excel decides from the user's regional setting). Next step: design a minimal fix (workbook/Region setting passed to TEXT and CELL) and test it under de-DE. Not fixed yet.

### TEXT() locale fix: scoping (not implemented)

TEXT is evaluated in crates/calc/src/eval/call.rs and calls `gridcraft_numfmt::text_function(value, code, date_system)`. Neither receives a locale; `Region` lives in crates/core and is a UI-level setting. A fix needs (a) a locale/region field readable through `self.host.workbook()` or the host, (b) a code translation step (e.g. de-DE: T->d, M->m, J->y, TT/TTT/TTTT, JJ/JJJJ, decimal comma and thousands dot) in front of `NumberFormat::parse_cached`, (c) tests for de-DE for the fixtures gc_text_codes_de and gc_cell_info_de. Risk: changes core evaluation semantics and will conflict with upstream if upstream adds its own locale model, so check upstream before starting. Upstream issue #889 (locale coercion, open) covers the related coercion side; PRs #2036, #2037 and #2787 are about sorting, not TEXT, and are not relevant to this fix.

## Arabic text rendering (CI render, run 47119158570)

Offscreen render of the UI with Arabic entered through `cell.set`: the letters are joined (shaped) and read right to left, and Arabic text in a cell is right-aligned by default; mixed Arabic and English text in one cell renders. Seen only in a software-rendered image on Linux with Noto fonts installed in CI, not on Windows. Not tested: sheet-level right-to-left layout (column A on the right), an Arabic UI language (the snapshot tool lists en, es, zh, ja, ko, ru, pt, de, cs, fr, tr, with no Arabic), Arabic-Indic digits, and typing/IME input. So an Arabic interface does not exist yet.

## Dependency audit (cargo audit, CI run 47143277398)

Found 2 vulnerabilities and 9 warnings. Fixed in commit 51e1619 (CI gate green): tokio 1.53.2 to 1.54.1 (RUSTSEC-2026-0386, unsound AsyncFd) and webpki-root-certs 1.0.9 to 1.0.12 (RUSTSEC-2026-0383, distrusted roots). Still open: `url` 2.5.8 (RUSTSEC-2026-0592, stack overflow in Url::origin() on nested blob: URLs; patched in 2.5.9, but `cargo update -p url` did not move it, cause not yet found). Unmaintained or yanked only: chrono, proc-macro-error, zbus_names, zvariant, zvariant_derive, async-executor, clipboard-win, pin-project-lite. This is dependency scanning only, not a full security review.

## First real Windows test (GitHub Actions windows-latest, run 47159667754, release v0.1.0-alpha.3)

- Silent MSI install (x64): msiexec exit code 0; files landed in `%LOCALAPPDATA%\Programs\Tsuki Studio\Tsuki Sheets` (gridcraft.exe, gridcraft-cli.exe, NOTICE, ATTRIBUTION.md).
- Portable gridcraft.exe launched: still running after 20 s, window title "Book1". A screenshot of the Windows desktop (1024x768 session) shows the window with a blank workbook, ribbon and status bar rendering. No update dialog appeared.
- Not tested: opening/saving files in the GUI, ARM64 (no ARM runner used), uninstall and upgrade, SmartScreen behaviour on a normal user machine, DPI scaling, fonts on a real display, installed-app launch from the Start menu, file associations.

## Opening fixtures in the Windows GUI (run 47163641960, v0.1.0-alpha.3, windows-latest, en-US session)

gridcraft.exe with an .xlsx path on the command line opened all four tried fixtures (gc_table_thisrow, gc_sort_collation, gc_text_codes_de, gc_normal_font_arial10); each window was still running 15 s later with the file name in the title. Screenshots read directly:
- gc_sort_collation: the SORT result column reads _x, 1, 10, 2, a c, ab, AB, a-b, ac, a-c, apfel, Apfel, Ärger, JO30-WE01-EGH, JO30-WE-1-, x_, x01, x-1, Zebra, which matches the Excel de-DE order stated in the fixture. #890 fix confirmed in the Windows GUI.
- gc_text_codes_de: the TEXT results still show the German codes unconverted (TT.10.JJJJ, JJJJ-10-TT, TTTT), unlike Excel de-DE's cached values. So the defect is also present in the GUI, with an en-US system locale. Whether it differs under a German region setting was not tested.
Not tested: saving from the GUI, other fixtures, opening via File > Open, drag and drop.

### TEXT() locale fix: what the code review found (update)

The region is available to the evaluator: `Workbook.region` (crates/model/src/workbook.rs) is set by the engine session from the application's Region setting, and the calc host exposes the workbook, so TEXT can read it. The blocker is `gridcraft-numfmt`: it has no region input at all, so even with translated codes it would print English month and day names and `.`/`,` separators (the fixture expects "Montag", "1.234,50"). A correct fix therefore means (1) a code translator for each language, (2) region-aware names and separators in numfmt's renderer, (3) tests per language. That is a multi-crate change, so it is not started; a partial post-processing hack was rejected because it would give wrong output in edge cases. Priority: medium (affects German and other non-English workbooks that use TEXT with date or number codes).

## Update: TEXT() with German format codes (upstream #889)

Fixed in Tsuki Sheets (commit 8bb8aacc). `TEXT()` now reads format codes in the workbook's region
(German: T/J/M, `,` decimal, `.` group, month and day names). The GUI takes the region from the OS
locale; the CLI takes `TSUKI_REGION=de-DE`. Evidence: fixtures run 47188125432, `gc_text_codes_de`
7 of 7 formulas match the cached Excel values in de-DE.

Limits: German only. A literal `.` or `,` inside a format is not swapped. The GUI path is built but
not yet checked on a German-locale Windows desktop. `CELL()`'s German info types are fixed
separately, below.

## Update: CELL() with German info types (upstream #889)

Fixed in Tsuki Sheets (commit b1c67bd4, and 28d4ffa8 for the file name). `CELL()` reads the German
info types as Excel does: `adresse`, `zeile`, `spalte`, `inhalt`, `typ`, `breite`, `dateiname`,
`schutz`, `farbe`, `klammern` and `präfix` (also typed `praefix`) mean the English types in every
region, so a workbook written by German Excel computes the same values. Separately, the CLI's
`check` opened files from bytes, so `CELL("filename")` was empty there; it now passes the file's
path, which is what Excel reports.

Evidence: fixtures run 47252572072, `gc_cell_info_de` 7 of 7 formulas match the values German
Excel 365 cached (B1:B8 = `$A$1`, 3, 3, 1234.5, TRUE, Info, `$A$1`, Info), with
`TSUKI_REGION=de-DE`.

Limits: the German info types only, which is what the fixture covers. `CELL()` under other
localisations (French, Spanish, …) has no fixture and is untested. The GUI path on a German-locale
Windows desktop is still untested.

## Arabic mirroring: partial on a real desktop, fixed (2026-12-04)

The offscreen renders showed each bar mirrored, so the interface was described as mirrored. Running
the real app on a Windows runner (workflow `tsuki-arabic.yml`: start it with its control port, send
`app.language.set` with `ar`, capture the window and the desktop) showed otherwise in alpha.5: the
title bar and the ribbon mirrored, while the sheet tab strip stayed left to right, the formula bar
kept its name box on the left, and the status bar kept Ready at the left and the zoom at the right.
A 20-second wait and a resize changed nothing, so it was not a half-drawn frame (runs 47274681201,
47274882196).

Cause: every bar asks `mirror::is_rtl`, which read egui's `Style::right_to_left`. That flag is set
once a frame by `SheetApp::logic` and does not reach every bar in the frame it draws in. Fixed by
reading the frame's language (`i18n::current_opt`, written at the top of every frame) and falling
back to the flag for a frame that sets no language; unit test
`the_frame_language_decides_and_the_style_flag_is_only_the_fallback` covers all four combinations.

Verified on a real Windows desktop after the fix (run 47276950278, built from the branch): caption
buttons left, AutoSave right, ribbon tabs and groups right to left, the name box at the right of the
formula bar, the sheet tab at the right of its strip with the navigation buttons beyond it, and the
zoom at the left of the status bar with Ready at the right. Not reviewed by a native speaker yet.

Dialogs on the same desktop (run 47279085214, opened through the control channel with `ui.dialog`):
Format Cells is mirrored throughout - title at the right, tabs right to left, labels right aligned,
OK and Cancel at the bottom left - and keeps its format codes in their invariant English, as it must.
Name Manager was mirrored except its New/Edit/Delete row, which sits at the top left. A first fix
for that row laid it out with `ui.with_layout`, which claims the whole available rectangle: the
dialog's frame and Close button were pushed off screen (run 47287193145, and the same in English). It
was reverted (3ac079b5), so the row is still at the left in Arabic; the fix has to reverse the draw
order inside `ui.horizontal` instead, the way the ribbon groups do. Only the Number tab of Format Cells was opened, so the other
tabs are still seen in offscreen renders only.

## Fixture run on current main (2026-12-04, run 47274015680)

The whole fixture set re-run on main after the Arabic mirroring and the locale fixes, artifacts read
directly:

- Without a region (en-US default): 18 of 19 files check clean, 0 mismatched values. The one that
  does not, `gc_text_codes_de`, reports 7 mismatched, which is the German-coded `TEXT()` fixture read
  by an en-US session - the same result the earlier baseline gave, and the expected one here.
- With `TSUKI_REGION=de-DE`: all five German files check clean, 0 mismatched each - `gc_text_codes_de`,
  `gc_cell_info_de`, `gc_coerce_de`, `gc_probe_dates_de` and `gc_sort_collation`. So the three
  defects the baseline reproduced in this group (TEXT codes, CELL info types, SORT collation) all
  pass now, against Excel's own cached values.

## Update: font rendering and default grid size (upstream #2099), measured on a Windows desktop

Source: GUI screenshot from run 47163641960 (windows-latest, 1024x768, 100% scaling, fixture gc_normal_font_arial10), zoomed 3x.
- Antialiasing: NOT reproduced. Cell text and row numbers show grey edge pixels (179 distinct colours in the grid crop).
- Grid size: reproduced as a measurement. Default rows are about 16 px high and default columns about 51 px wide. Excel's default (15 pt row, 8.43-char column) is 20 px by 64 px at 96 DPI, so the grid is about 80% of Excel's size, which matches the issue.
Limits: one runner, one scaling level, no Excel side by side (Excel sizes are its documented defaults). 125/150/200% scaling was not tested. No fix yet.

## Update: default grid size now matches Excel (upstream #2099)

DISPLAY_SCALE changed from 0.8 to 1.0. Windows desktop screenshot (run 47194633738, 1024x768, 100% scaling): rows 20 px, columns 64 px, the same as Excel's defaults (before: 16 px and 51 px). The gate passed on the branch (run 47220170142). Three UI tests hardcoded the old geometry and were adjusted.

Scaling: the same workbook rendered offscreen at pixels-per-point 1.0, 1.25, 1.5 and 2.0 (run
47252143783, 1280x800 up to 2560x1600). Grid row pitch measured 16, 20, 24 and 32 px, exactly
proportional, and the ribbon, formula bar, status bar and sheet tabs scale with it; the 1.0 and 2.0
renders laid out identically, with no clipped or overlapping text. These are Linux offscreen
renders, not a Windows desktop: a real Windows DPI change and Windows text antialiasing at those
scales are still untested.

## Update: shared image fixture (graphics, related to #3847)

Fixture gc_shared_image (one PNG used by pictures on 4 sheets), round trip from fixtures run 47043293023 (CLI `run`): the file keeps one media part (xl/media/image1.png) and all four pictures with the same relation target. Size is unchanged (2286000 x 2286000 EMU). The anchor is rewritten from oneCellAnchor to twoCellAnchor (col 2 to 5). I did not render the result in Excel, so how it looks there is untested. #3847 itself (graphics from a Windows 11 user's files) is still not reproduced because no fixture exists for it.

## Update: Arabic interface language and sheet-level right-to-left

Added an Arabic interface language (`ar`, picker name العربية). The catalog covers every string the Romanian catalog covers (about 1,190), plus the equation error messages. It is an AI-assisted draft, not reviewed by a native speaker, and no Excel localisation was consulted. The full CI gate passed on the branch (run 47238685704), including the tests that require every catalog to translate the same strings with the same placeholders.

Sheet-level right-to-left already exists upstream (View > Sheet Right-to-Left). The existing tests `right_to_left::column_a_is_drawn_on_the_right_and_clicks_hit_the_mirrored_cells` and `left_and_right_arrows_follow_the_screen` pass in CI.

Not done or not tested at that point: mirroring the ribbon and dialogs themselves, Arabic-Indic
digits, IME typing, and a visual check of the Arabic interface on Windows. Arabic glyphs need the
Noto Sans Arabic face from the craft fonts, or a system Arabic font.

## Update: the Arabic interface is mirrored

An Arabic interface now mirrors. `Style::right_to_left` is set from the language, which turns egui's
own widgets around (menus, popups, combo boxes, checkboxes, scroll bars, resize grips), and the
app's own bars lay their rows out right to left (`crates/ui-egui/src/mirror.rs`). Mirrored: the
ribbon tab row (ملف at the right edge), the formula bar (Name Box at the right, its dropdown at the
box's left, fx / ✓ / ✕ to the left of it, the field filling the rest, the expand chevron at the far
left) and the status bar (zoom at the left, Ready at the right).

Evidence: offscreen renders of one workbook in English and in Arabic, run 47255097823
(`mirror-en.png`, `mirror-ar.png` in the tsuki-mirror artifact). The full CI gate passed on the
branch (runs 47254337357 and 47255101429). The first render showed two defects that are now fixed:
the Name Box painted under the field, and then its dropdown chevron sat on top of the text.

Dialogs: the OK/Cancel footers and the other far-end clusters in dialogs now sit at the left in an
Arabic interface, and egui puts a dialog's close button at the left by itself. Evidence: offscreen
Arabic renders of Format Cells, Insert Paste and Name Manager (run 47257103880); the full gate
passed (run 47257107855).

Those four items are now done as well: a dialog's own tab strip (its tab row is laid out right to
left and stays one row tall), Format Cells' two columns (Category and Sample swap sides), the title
bar (quick-access controls at the right, search/share/comments/theme at the left, caption buttons at
the left with Close furthest left, the workbook title still centred) and the sheet tab strip (tabs
start at the right with the navigation arrows beyond them, New sheet to their left, the horizontal
scrollbar filling the left of the bar, and tab drag-reorder running the other way).

The ribbon's groups are mirrored too. Each tab now builds its groups as closures, so a mirrored
ribbon draws them in the other order: Paste at the right edge, then Font, Alignment, Number, Styles,
Cells and Editing leftward. The row keeps its own scroll offset, because egui's `ScrollArea` only
scrolls content that overflows to the right; the left arrow reveals the groups the row hides.

The Name Manager's labels are translated now: its buttons, column headers and empty-list note go
through the catalog, and the missing keys were added to cs, de, es, fr, ko, nl, sr, tr and zh (ja
already had them).

Evidence: merged to main as a1161f8f (tab strip), 46635c09 (title bar), 4544fabe (ribbon groups)
and 838176dd (Name Manager strings), each behind a passing full CI gate (runs 47267094740,
47267455811, 47269757045, 47268996854). Offscreen renders: 47267098074 (tab strip), 47266562856
(title bar), 47269760963 (ribbon groups, Arabic and English side by side), 47271204802 (all of it on
main). The first ribbon attempt put every group after the first off to the left, overlapping, which
is why the groups are now drawn in reverse order instead of in a right-to-left layout.

Not tested: the Arabic interface on a real Windows desktop, clicking the mirrored ribbon arrows,
dragging a sheet tab in a mirrored strip, the mirrored caption buttons, Arabic-Indic digits, IME
typing.

## Update: the ARM64 build runs (Windows on ARM)

Until now the ARM64 binaries were only packaged, never run. Run 47262410547 on a `windows-11-arm`
runner (image windows-11-vs2026-arm64, PROCESSOR_ARCHITECTURE=ARM64), using the v0.1.0-alpha.4
assets:
- `gridcraft-cli.exe --version` prints `gridcraft-cli 0.20.0` and exits 0; the GUI's file and
  product versions are 0.20.0.
- `check` on the 19 public fixtures: 17 match every cached Excel value. The two that report
  mismatches are the German fixtures (gc_cell_info_de 6, gc_text_codes_de 7) run in the runner's
  en-US session without TSUKI_REGION=de-DE, which is the same result the x64 build gives there.
- The GUI opens a real window (title "Book1", 1040x736), and the window capture shows the ribbon,
  formula bar, grid, sheet tab and status bar drawn normally. The desktop capture itself is the
  runner's first-run privacy page over the window; the window was captured with PrintWindow.

Not tested: the ARM64 MSI (only the portable zip was used), an Excel round trip of a file saved on
ARM, and how the app behaves on real ARM hardware rather than a virtual runner.

## Update: the Name Manager button row (2026-12-04)

Two attempts, both checked on a real Windows desktop with the Arabic interface.

- Attempt 1 (c069f167): `ui.with_layout(mirror::row(...))`. The dialog broke: frame, title and Close pushed off screen, in English as well as Arabic. Reverted in 3ac079b5.
- Attempt 2 (a1179f5c, on main): draw New, Edit and Delete in reverse order inside the plain `ui.horizontal`. The dialog stays intact and the three buttons read in the right order, but the row still hugs the left edge of the dialog (package run 47289385564, Arabic desktop run 47291104510).
- Attempt 3 (branch names-rtl-start, PR #2, closed): back to `mirror::row` now that `mirror::far_end` was known to work in this dialog. Broke the same way as attempt 1 (package run 47291400216, Arabic desktop run 47293391151): no frame, no title, no Close, the contents floating on the bare grid.

Cause, established from the three captures: a right-to-left layout inside `with_layout` takes its width from the available width, and this dialog sizes itself from its content, so the row asks for an unbounded width and the frame grows past the window. `mirror::far_end` is safe only because in a mirrored interface it is left-to-right.

- Attempt 4 (d230019a, on main): the row is allocated at the dialog's own width first (`ui.allocate_ui_with_layout` with `width - 20`, the same width the dialog sets as its minimum), so the right-to-left layout is bounded and the buttons start at the right edge. The offscreen render of the dialog in Arabic (run 47293714735, `tsuki-dialog-shot.yml`) shows the frame, the title, the header row, "no names defined" and Close all intact, with New at the right edge, then Edit, then Delete. The English render and a Windows desktop capture of a package built from it are the remaining checks.

The lesson for any row inside one of these dialogs: `mirror::row` is only safe once the row has a bounded width; an auto-sizing window gives it none until something else in the dialog has set the width.

## Update: Arabic strings that never reached the catalog (2026-12-04)

The six-tab desktop capture (run 47297849264) showed Theme Colors, Standard Colors, More Colors and Preview still in English inside the Arabic Format Cells dialog. They were not missing catalog rows: they were English literals drawn straight into the widgets (widgets.rs, border_preview.rs, equation.rs), so the catalog was never asked. They now go through tr(ui, ...) and ar.rs has rows for them (abf5a605); the offscreen Arabic renders of the Font and Border tabs (runs 47300049338, 47301011234) show ألوان النسق, الألوان القياسية, مزيد من الألوان... and معاينة. Wording is a draft and is on the ARABIC_REVIEW.md list.

Known gap left: inside the Font tab the palette section labels and the swatch grids stay anchored to the left edge in Arabic, where Excel puts them at the right. The palette is drawn inside a popup that sizes itself to its content, the same situation that made a right-to-left layout explode the Name Manager dialog, so it needs the bounded-width treatment before it is attempted.

## English button labels hardcoded in dialogs (audit 2026-12-04, refreshed 2026-12-06)

Same class as the palette labels: drawn as literals, so the catalog is never asked. The 2026-12-04
audit listed Replace All, Replace, Find All, Find Next, Blank workbook, Delete, Reset All, Options,
Ignore Once, Add to Dictionary, Change, Change All, Keep and Cancel.

On 2026-12-06 every one of those was found already routed through the catalog (`tr(...)`), so that
table described a state that no longer existed. A fresh sweep of `crates/ui-egui/src/dialogs` and
`widgets.rs` for English literals drawn straight into widgets found a different, smaller set, now
routed as well:

| Where | Label |
|---|---|
| dialogs/find.rs | Special…, {count} cell(s) found |
| dialogs/show.rs | Browse…, Open…, the "Do you want to save the changes you made to {title}?" prompt and its Don't Save / Cancel / Save buttons, "Save a copy as .{fmt}", the engine command count line |
| dialogs/analysis.rs | Add, Don't Replace, "{range} already holds data. Replace it with the model?" |
| dialogs/spelling.rs | OK |
| dialogs/cond_format_rules.rs | "{n}. {kind}  applies to {ranges}" |
| dialogs/command_search.rs | the "Type a command, e.g. freeze, chart, bold…" hint |
| widgets.rs | Hex, New, and the colour picker's OK |

Six of these keys had no Arabic row: Save Anyway, Save as Tsuki Sheets Workbook…, Don't Replace,
"{range} already holds data. Replace it with the model?", "Save a copy as .{fmt}" and
"{n}. {kind}  applies to {ranges}". They are now in `ar.rs` as draft wording and are on the
ARABIC_REVIEW.md list.

Left in English on purpose: the About box's licence sentence ("Based on GridCraft by the ArtCraft
team (MIT OR Apache-2.0)…"). It is an attribution notice, and a translation of it would not be the
notice.

The same sweep then covered the surfaces outside the dialogs (2026-12-06): the title bar, the
conditional formatting menus, the table context tab, the Automate tab, the sheet tab bar, the cell
filter menu, the task panes and the equation dialog. Twenty-two labels there had Arabic rows and
were drawn as English literals; twenty-two more had no row and are added as draft wording. Still
English: the macro and script editor, the control-channel form, and the hover labels on ribbon icon
buttons.

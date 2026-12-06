# Tsuki Sheets user guide (alpha)

Tsuki Sheets is an open-source spreadsheet for Windows based on GridCraft, made by Tsuki Studio. It opens and saves .xlsx, and reads .csv and .tsv.

## Status
Early alpha. The installers have not been tested on a real Windows machine by the project yet, and are unsigned, so Windows SmartScreen will warn. Do not use it for important files without keeping a copy of the original.

## Install
Download from https://github.com/tsukistudio-dev/tsuki-sheets/releases
- MSI installer: x64 or ARM64. Per-user install needs no administrator rights.
- Portable zip: unzip and run tsukisheets.exe (the program file keeps its upstream name).
Check the download against SHA256SUMS.txt from the same release.

## Known limits (verified)
- TEXT() and CELL() do not understand localized format codes such as German T/J (see USER_FEEDBACK.md).
- Round trip of the 19 test fixtures through the command-line tool shows no differences, but Excel itself was not used to open the saved files.
- No Excel comparison of speed was made.

## Report a problem
Open an issue at https://github.com/tsukistudio-dev/tsuki-sheets/issues with the file (if you can share it) and the steps.

## Licence
MIT OR Apache-2.0, with upstream attribution kept (NOTICE, ATTRIBUTION.md).

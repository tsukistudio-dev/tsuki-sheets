//! `TEXT()` in a region whose format-code letters are not English (Tsuki Sheets addition).
//!
//! Excel reads the format argument of `TEXT` in the language of the running Excel: a German
//! Excel writes `TEXT(A1,"TT.MM.JJJJ")` into the file, and reads `yyyy-mm-dd` as literal text.
//! Everything else in this crate is English and canonical, so for a German region the code is
//! rewritten here before it is handed to the canonical renderer, and the result is localized.
//! Only German is supported; every other region goes through `text_function` unchanged.
//!
//! Known limits, kept deliberately small: month and day names, the German letters `T`, `J`, `M`,
//! `m`, and the decimal and group separators. Lower-case `m` next to no `h` or `s` is read as
//! minutes (German Excel's rule), and is rendered as a literal minute value.

use gridcraft_core::date::datetime_from_serial;
use gridcraft_core::{CellError, DateSystem, Region, Value};

/// True for regions this module translates.
pub(crate) fn translates(region: &Region) -> bool {
    region.tag.starts_with("de")
}

/// One piece of a format code: text the translator must not touch, or code.
enum Piece<'a> {
    Literal(&'a str),
    Code(&'a str),
}

/// Splits at quoted strings, `[...]` brackets and backslash escapes.
fn pieces(code: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let b: Vec<(usize, char)> = code.char_indices().collect();
    let mut start = 0;
    let mut i = 0;
    let end_of = |k: usize| b.get(k).map_or(code.len(), |&(p, _)| p);
    while i < b.len() {
        let c = b[i].1;
        let lit_end = match c {
            '"' => {
                let mut j = i + 1;
                while j < b.len() && b[j].1 != '"' {
                    j += 1;
                }
                Some((j + 1).min(b.len()))
            }
            '[' => {
                let mut j = i + 1;
                while j < b.len() && b[j].1 != ']' {
                    j += 1;
                }
                Some((j + 1).min(b.len()))
            }
            '\\' | '_' | '*' => Some((i + 2).min(b.len())),
            _ => None,
        };
        if let Some(e) = lit_end {
            if start < end_of(i) {
                out.push(Piece::Code(&code[start..end_of(i)]));
            }
            out.push(Piece::Literal(&code[end_of(i)..end_of(e)]));
            start = end_of(e);
            i = e;
        } else {
            i += 1;
        }
    }
    if start < code.len() {
        out.push(Piece::Code(&code[start..]));
    }
    out
}

fn quote(s: &str) -> String {
    format!("\"{s}\"")
}

/// `TEXT(v, code)` for a German region. `None` when the value is not a plain number (the caller
/// then uses the canonical path).
pub(crate) fn text_de(v: &Value, code: &str, sys: DateSystem, region: &Region) -> Option<Result<String, CellError>> {
    let n = match v.scalar() {
        Value::Number(n) if n.is_finite() => n,
        Value::Empty => 0.0,
        _ => return None,
    };
    let ps = pieces(code);
    let code_has = |f: &dyn Fn(char) -> bool| ps.iter().any(|p| matches!(p, Piece::Code(c) if c.chars().any(f)));
    let literal_has_sep = ps.iter().any(|p| matches!(p, Piece::Literal(l) if l.contains(['.', ',']) && !l.starts_with('[')));
    let has_time = code_has(&|c| matches!(c, 'h' | 'H' | 's' | 'S'));
    let date_ctx = code_has(&|c| matches!(c, 'T' | 't' | 'J' | 'j' | 'M' | 'm' | 'y' | 'Y' | 'd' | 'D' | 'h' | 'H' | 's' | 'S'));
    let dt = if date_ctx { datetime_from_serial(sys, n.floor()) } else { None };
    let mut out = String::new();
    for p in &ps {
        match p {
            Piece::Literal(l) => out.push_str(l),
            Piece::Code(c) => {
                let cs: Vec<char> = c.chars().collect();
                let mut i = 0;
                while i < cs.len() {
                    let ch = cs[i];
                    let mut run = 1;
                    while i + run < cs.len() && cs[i + run] == ch {
                        run += 1;
                    }
                    match ch {
                        'T' | 't' => out.push_str(&ch_run('d', run)),
                        'J' | 'j' => out.push_str(&ch_run('y', run)),
                        // English-only letters are plain text in a German Excel.
                        'y' | 'Y' | 'd' | 'D' => {
                            for _ in 0..run {
                                out.push('\\');
                                out.push(ch);
                            }
                        }
                        'M' => match (&dt, run) {
                            (Some(d), 1) => out.push_str(&quote(&d.month.to_string())),
                            (Some(d), 2) => out.push_str(&quote(&format!("{:02}", d.month))),
                            (Some(d), 3) => out.push_str(&quote(region.months_abbr.get(d.month as usize - 1).copied().unwrap_or(""))),
                            (Some(d), 4) => out.push_str(&quote(region.month_name(d.month, false))),
                            (Some(d), _) => out.extend(region.month_name(d.month, false).chars().take(1).map(|c| format!("\"{c}\"")).next()),
                            (None, _) => out.push_str(&ch_run('m', run)),
                        },
                        'm' if !has_time => {
                            let minute = ((n - n.floor()) * 1440.0).round() as i64 % 60;
                            match run {
                                1 => out.push_str(&quote(&minute.to_string())),
                                _ => out.push_str(&quote(&format!("{minute:02}"))),
                            }
                        }
                        ',' | '.' if !date_ctx => out.push(if ch == ',' { '.' } else { ',' }),
                        _ => out.push_str(&ch_run(ch, run)),
                    }
                    i += run;
                }
            }
        }
    }
    // Day names: canonical `ddd`/`dddd` would be English, so they become literals too.
    let out = localize_day_names(&out, dt.as_ref().map(|d| d.weekday), region);
    let r = crate::text_function(v, &out, sys);
    Some(match r {
        Ok(s) if !date_ctx && !literal_has_sep => Ok(swap_separators(&s, region)),
        other => other,
    })
}

fn ch_run(c: char, n: usize) -> String {
    std::iter::repeat_n(c, n).collect()
}

fn swap_separators(s: &str, region: &Region) -> String {
    s.chars()
        .map(|c| {
            if c == '.' {
                region.decimal
            } else if c == ',' {
                region.group
            } else {
                c
            }
        })
        .collect()
}

/// Replaces `ddd` and `dddd` in canonical code with the region's weekday name as a literal.
fn localize_day_names(code: &str, weekday: Option<u32>, region: &Region) -> String {
    let Some(w) = weekday else { return code.to_string() };
    let mut out = String::new();
    for p in pieces(code) {
        match p {
            Piece::Literal(l) => out.push_str(l),
            Piece::Code(c) => {
                let cs: Vec<char> = c.chars().collect();
                let mut i = 0;
                while i < cs.len() {
                    let ch = cs[i];
                    let mut run = 1;
                    while i + run < cs.len() && cs[i + run] == ch {
                        run += 1;
                    }
                    if ch == 'd' && run >= 3 {
                        let names = if run == 3 { &region.weekdays_abbr } else { &region.weekdays };
                        out.push_str(&quote(names.get(w as usize).copied().unwrap_or("")));
                    } else {
                        out.push_str(&ch_run(ch, run));
                    }
                    i += run;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::text_function_in;
    use gridcraft_core::{DateSystem, Value, region};

    fn de(v: f64, code: &str) -> String {
        text_function_in(&Value::Number(v), code, DateSystem::D1900, region::find("de-DE").unwrap()).unwrap()
    }
    fn en(v: f64, code: &str) -> String {
        text_function_in(&Value::Number(v), code, DateSystem::D1900, region::default_region()).unwrap()
    }

    // The expected strings are the ones German Excel 365 cached in KNUFFIXX gc_text_codes_de.
    #[test]
    fn german_codes_match_german_excel() {
        assert_eq!(de(45215.0, "TT.MM.JJJJ"), "16.10.2023");
        assert_eq!(de(45215.0, "JJJJ-MM-TT"), "2023-10-16");
        assert_eq!(de(45215.0, "TTTT"), "Montag");
        assert_eq!(de(45215.0, "MMMM JJJJ"), "Oktober 2023");
        assert_eq!(de(1234.5, "#.##0,00"), "1.234,50");
        assert_eq!(de(1234.5, "0,0"), "1234,5");
        // English letters are plain text, and a lower-case m is a minute.
        assert_eq!(de(45215.0, "yyyy-mm-dd"), "yyyy-00-dd");
    }

    #[test]
    fn english_region_is_unchanged() {
        assert_eq!(en(45215.0, "yyyy-mm-dd"), "2023-10-16");
        assert_eq!(en(45215.0, "dddd"), "Monday");
        assert_eq!(en(1234.5, "#,##0.00"), "1,234.50");
        assert_eq!(en(45215.0, "TT.MM.JJJJ"), "TT.10.JJJJ");
    }

    #[test]
    fn german_time_codes_and_literals() {
        assert_eq!(de(45215.5, "TT.MM.JJJJ hh:mm"), "16.10.2023 12:00");
        assert_eq!(de(45215.0, "\"Tag: \"TTT"), "Tag: Mo");
    }
}

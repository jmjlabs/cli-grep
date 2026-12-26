use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[cfg(feature = "wasm")]
pub mod wasm;

use regex::RegexBuilder;

#[derive(Debug, Default, Clone, Copy)]
pub struct GrepOptions {
    pub ignore_case: bool,
    pub invert_match: bool,
    pub line_number: bool,
    pub count_only: bool,
    pub recursive: bool,
    pub show_filename: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MatchStats {
    pub matched_lines: u64,
}

pub fn compile_pattern(pattern: &str, ignore_case: bool) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(pattern)
        .case_insensitive(ignore_case)
        .build()
}

pub fn grep_reader<R: BufRead, W: Write>(
    mut reader: R,
    writer: &mut W,
    re: &regex::Regex,
    label: Option<&str>,
    opts: GrepOptions,
) -> io::Result<MatchStats> {
    let mut line = String::new();
    let mut line_no: u64 = 0;
    let mut matched_lines: u64 = 0;

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        line_no += 1;
        let text = line.trim_end_matches(&['\r', '\n'][..]);
        let is_match = re.is_match(text) ^ opts.invert_match;

        if is_match {
            matched_lines += 1;
            if !opts.count_only {
                if opts.show_filename
                    && let Some(name) = label
                {
                    write!(writer, "{name}:")?;
                }
                if opts.line_number {
                    write!(writer, "{line_no}:")?;
                }
                writeln!(writer, "{text}")?;
            }
        }
    }

    if opts.count_only {
        if opts.show_filename
            && let Some(name) = label
        {
            writeln!(writer, "{name}:{matched_lines}")?;
        } else {
            writeln!(writer, "{matched_lines}")?;
        }
    }

    Ok(MatchStats { matched_lines })
}

pub fn collect_files(paths: &[String], recursive: bool) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        let path = Path::new(p);
        if path.is_dir() {
            if recursive {
                walk_dir(path, &mut out)?;
            } else {
                return Err(io::Error::new(
                    io::ErrorKind::IsADirectory,
                    format!("{p}: Is a directory (use -r)"),
                ));
            }
        } else {
            out.push(path.to_path_buf());
        }
    }
    Ok(out)
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            walk_dir(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

pub fn grep_file<W: Write>(
    path: &Path,
    writer: &mut W,
    re: &regex::Regex,
    opts: GrepOptions,
) -> io::Result<MatchStats> {
    let file = File::open(path)?;
    let label = path.to_string_lossy();
    grep_reader(BufReader::new(file), writer, re, Some(&label), opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn matches_regex_case_insensitive_and_line_numbers() {
        let re = compile_pattern(r"^err.*\d+", true).unwrap();
        let input = "INFO ok\nError 404\nWARN low\nerror 500\n";
        let mut out = Vec::new();
        let opts = GrepOptions {
            line_number: true,
            ..Default::default()
        };
        let stats = grep_reader(Cursor::new(input), &mut out, &re, None, opts).unwrap();
        assert_eq!(stats.matched_lines, 2);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "2:Error 404\n4:error 500\n"
        );
    }

    #[test]
    fn supports_invert_match_and_count_only() {
        let re = compile_pattern("skip", false).unwrap();
        let input = "keep1\nskip\nkeep2\n";
        let mut out = Vec::new();
        let opts = GrepOptions {
            invert_match: true,
            count_only: true,
            ..Default::default()
        };
        let stats = grep_reader(Cursor::new(input), &mut out, &re, None, opts).unwrap();
        assert_eq!(stats.matched_lines, 2);
        assert_eq!(String::from_utf8(out).unwrap(), "2\n");
    }
}

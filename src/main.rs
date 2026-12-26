use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_grep::{GrepOptions, collect_files, compile_pattern, grep_file, grep_reader};

#[derive(Parser, Debug)]
#[command(
    name = "cli-grep",
    version,
    about = "Search for regex patterns in files or standard input"
)]
struct Cli {
    /// Ignore case distinctions in pattern and input
    #[arg(short = 'i', long = "ignore-case")]
    ignore_case: bool,

    /// Select non-matching lines
    #[arg(short = 'v', long = "invert-match")]
    invert_match: bool,

    /// Prefix each line of output with 1-based line number
    #[arg(short = 'n', long = "line-number")]
    line_number: bool,

    /// Print only a count of matching lines per file
    #[arg(short = 'c', long = "count")]
    count_only: bool,

    /// Recursively search directories
    #[arg(short = 'r', long = "recursive")]
    recursive: bool,

    /// Regular expression pattern
    pattern: String,

    /// Files or directories to search (reads stdin when omitted)
    paths: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let re = match compile_pattern(&cli.pattern, cli.ignore_case) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("cli-grep: invalid pattern: {err}");
            return ExitCode::from(2);
        }
    };

    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    if cli.paths.is_empty() {
        let opts = GrepOptions {
            ignore_case: cli.ignore_case,
            invert_match: cli.invert_match,
            line_number: cli.line_number,
            count_only: cli.count_only,
            recursive: false,
            show_filename: false,
        };
        let stdin = io::stdin();
        return match grep_reader(stdin.lock(), &mut writer, &re, None, opts) {
            Ok(stats) => {
                let _ = writer.flush();
                if stats.matched_lines > 0 {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(err) => {
                eprintln!("cli-grep: stdin: {err}");
                ExitCode::from(2)
            }
        };
    }

    let files = match collect_files(&cli.paths, cli.recursive) {
        Ok(f) => f,
        Err(err) => {
            eprintln!("cli-grep: {err}");
            return ExitCode::from(2);
        }
    };

    let opts = GrepOptions {
        ignore_case: cli.ignore_case,
        invert_match: cli.invert_match,
        line_number: cli.line_number,
        count_only: cli.count_only,
        recursive: cli.recursive,
        show_filename: cli.recursive || files.len() > 1,
    };

    let mut total_matches = 0u64;
    let mut had_error = false;

    for path in &files {
        match grep_file(path, &mut writer, &re, opts) {
            Ok(stats) => total_matches += stats.matched_lines,
            Err(err) => {
                eprintln!("cli-grep: {}: {err}", path.display());
                had_error = true;
            }
        }
    }

    let _ = writer.flush();
    if had_error {
        ExitCode::from(2)
    } else if total_matches > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

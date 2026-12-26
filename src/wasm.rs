use std::io::Cursor;

use wasm_bindgen::prelude::*;

use crate::{GrepOptions, compile_pattern, grep_reader};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Filters lines matching a regex pattern using `cli-grep`'s streaming engine.
#[wasm_bindgen]
pub fn run_grep(
    pattern: &str,
    input: &str,
    ignore_case: bool,
    invert_match: bool,
    line_number: bool,
    count_only: bool,
) -> String {
    let re = match compile_pattern(pattern, ignore_case) {
        Ok(r) => r,
        Err(e) => {
            return format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json(&e.to_string())
            );
        }
    };
    let opts = GrepOptions {
        ignore_case,
        invert_match,
        line_number,
        count_only,
        recursive: false,
        show_filename: false,
    };
    let mut out = Vec::new();
    let stats =
        grep_reader(Cursor::new(input.as_bytes()), &mut out, &re, None, opts).unwrap_or_default();
    let output = String::from_utf8_lossy(&out);
    format!(
        "{{\"ok\":true,\"matched\":{},\"output\":\"{}\"}}",
        stats.matched_lines,
        escape_json(&output)
    )
}

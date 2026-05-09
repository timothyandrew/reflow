use std::io::{self, Read, Write};
use std::process::{Command, Stdio};

use clap::Parser;
use regex::Regex;

/// Unwrap and dehyphenate text copied from PDFs.
///
/// Reads from stdin, writes reflowed paragraphs to stdout. Joins line-broken
/// words ("proces-\nsors" -> "processors"), preserves intentional compound
/// hyphens ("single-instruction-\nmultiple-data" -> "single-instruction-multiple-data"),
/// collapses internal whitespace, and keeps blank-line paragraph breaks.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// Also pipe the result through `pbcopy` (macOS clipboard).
    #[arg(short, long)]
    copy: bool,

    /// Normalize curly quotes/apostrophes to ASCII (' and ").
    #[arg(short = 'q', long, default_value_t = true)]
    normalize_quotes: bool,
}

fn main() -> io::Result<()> {
    let args = Args::parse();

    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let mut out = reflow(&input);
    if args.normalize_quotes {
        out = normalize_quotes(&out);
    }

    io::stdout().write_all(out.as_bytes())?;
    if !out.ends_with('\n') {
        io::stdout().write_all(b"\n")?;
    }

    if args.copy {
        pbcopy(&out)?;
    }

    Ok(())
}

fn reflow(input: &str) -> String {
    let para_split = Regex::new(r"\n[ \t]*\n+").unwrap();
    let paragraphs: Vec<&str> = para_split.split(input).collect();

    paragraphs
        .iter()
        .map(|p| reflow_paragraph(p))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn reflow_paragraph(p: &str) -> String {
    let soft_hyphen = Regex::new(r"([\w-]+)-\n[ \t]*(\w+)").unwrap();
    let mut result = p.to_string();
    loop {
        let new = soft_hyphen.replace_all(&result, |caps: &regex::Captures| {
            let left = &caps[1];
            let right = &caps[2];
            if left.contains('-') {
                format!("{left}-{right}")
            } else {
                format!("{left}{right}")
            }
        });
        if new == result {
            break;
        }
        result = new.into_owned();
    }

    let ws = Regex::new(r"\s+").unwrap();
    ws.replace_all(result.trim(), " ").into_owned()
}

fn normalize_quotes(s: &str) -> String {
    s.replace(['\u{2018}', '\u{2019}', '\u{201B}'], "'")
        .replace(['\u{201C}', '\u{201D}', '\u{201F}'], "\"")
}

fn pbcopy(s: &str) -> io::Result<()> {
    let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(s.as_bytes())?;
    }
    child.wait()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_simple_line_break_hyphen() {
        let input = "we should use our proces-\nsors as efficiently";
        assert_eq!(reflow(input), "we should use our processors as efficiently");
    }

    #[test]
    fn keeps_compound_hyphen_across_break() {
        let input = "support single-instruction-\nmultiple-data instructions";
        assert_eq!(
            reflow(input),
            "support single-instruction-multiple-data instructions"
        );
    }

    #[test]
    fn preserves_paragraph_breaks() {
        let input = "first para\nstill first.\n\nsecond para\nstill second.";
        assert_eq!(
            reflow(input),
            "first para still first.\n\nsecond para still second."
        );
    }

    #[test]
    fn collapses_internal_whitespace() {
        let input = "lots   of\n\tspace\n  here";
        assert_eq!(reflow(input), "lots of space here");
    }

    #[test]
    fn normalize_quotes_converts_curly() {
        assert_eq!(
            normalize_quotes("\u{2018}hi\u{2019} \u{201C}there\u{201D}"),
            "'hi' \"there\""
        );
    }
}

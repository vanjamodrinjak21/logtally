use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const TOP: usize = 20;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away, for example `logtally | head`.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("logtally: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Parsed command line: how many patterns to print and which files to read.
#[derive(Debug, PartialEq)]
struct Args {
    top: usize,
    files: Vec<OsString>,
}

/// Parses `[-n <count>] [file...]`. Anything that is not `-n` is a file name.
fn parse_args<I: IntoIterator<Item = OsString>>(args: I) -> Result<Args, String> {
    let mut top = TOP;
    let mut files = Vec::new();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if arg.to_str() == Some("-n") {
            let value = it.next().ok_or_else(|| "-n needs a count".to_string())?;
            let text = value
                .to_str()
                .ok_or_else(|| "-n count is not valid UTF-8".to_string())?;
            top = text
                .parse()
                .map_err(|_| format!("invalid -n count: {text}"))?;
        } else {
            files.push(arg);
        }
    }
    Ok(Args { top, files })
}

fn run() -> io::Result<()> {
    let args = parse_args(std::env::args_os().skip(1))
        .map_err(|m| io::Error::new(io::ErrorKind::InvalidInput, m))?;
    let mut data = Vec::new();
    if args.files.is_empty() {
        io::stdin().read_to_end(&mut data)?;
    }
    for f in args.files {
        data.extend(std::fs::read(f)?);
        data.push(b'\n');
    }
    let text = String::from_utf8_lossy(&data);
    let mut out = io::stdout().lock();
    for (pattern, count) in logtally::tally(text.lines())
        .into_iter()
        .take(args.top)
    {
        writeln!(out, "{count:>7}  {pattern}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        parse_args(args.iter().map(|s| OsString::from(*s)))
    }

    #[test]
    fn defaults_to_top_twenty_without_n() {
        assert_eq!(
            parse(&["app.log"]),
            Ok(Args { top: TOP, files: vec![OsString::from("app.log")] })
        );
    }

    #[test]
    fn parses_n_count_and_keeps_files() {
        assert_eq!(
            parse(&["-n", "5", "a.log", "b.log"]),
            Ok(Args {
                top: 5,
                files: vec![OsString::from("a.log"), OsString::from("b.log")],
            })
        );
        assert_eq!(parse(&["a.log", "-n", "0"]).map(|a| a.top), Ok(0));
    }

    #[test]
    fn rejects_missing_or_invalid_n_count() {
        assert!(parse(&["-n"]).is_err());
        assert!(parse(&["-n", "-3"]).is_err());
        assert!(parse(&["-n", "many"]).is_err());
    }
}

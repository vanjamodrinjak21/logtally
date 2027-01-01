use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

const TOP: usize = 20;

const USAGE: &str = "\
Usage: logtally [-n <count>] [--min <count>] [--percent] [file...]

Counts log lines per pattern and prints the most frequent ones.
Reads standard input when no file is given.

Options:
  -n <count>       Print <count> patterns instead of 20
  --min <count>    Hide patterns seen fewer than <count> times
  --percent        Also print each pattern's share of all lines
  -h, --help     Print this help and exit
  -V, --version  Print the version and exit
";

/// A request to print information instead of counting lines.
#[derive(Debug, PartialEq)]
enum Info {
    Help,
    Version,
}

/// Finds `-h`/`--help` or `-V`/`--version`, ignoring the value that follows `-n` or `--min`.
fn info_request(args: &[OsString]) -> Option<Info> {
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.to_str() {
            Some("-n") | Some("--min") => {
                it.next();
            }
            Some("-h") | Some("--help") => return Some(Info::Help),
            Some("-V") | Some("--version") => return Some(Info::Version),
            _ => {}
        }
    }
    None
}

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
    min: usize,
    percent: bool,
    files: Vec<OsString>,
}

/// Parses `[-n <count>] [--min <count>] [--percent] [file...]`. Any other argument starting
/// with `-` is an unknown option; everything else is a file name. A lone `-` is a file name.
fn parse_args<I: IntoIterator<Item = OsString>>(args: I) -> Result<Args, String> {
    let mut top = TOP;
    let mut min = 0;
    let mut percent = false;
    let mut files = Vec::new();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if arg.to_str() == Some("--percent") {
            percent = true;
        } else if arg.to_str() == Some("-n") {
            let value = it.next().ok_or_else(|| "-n needs a count".to_string())?;
            let text = value
                .to_str()
                .ok_or_else(|| "-n count is not valid UTF-8".to_string())?;
            top = text
                .parse()
                .map_err(|_| format!("invalid -n count: {text}"))?;
        } else if arg.to_str() == Some("--min") {
            let value = it.next().ok_or_else(|| "--min needs a count".to_string())?;
            let text = value
                .to_str()
                .ok_or_else(|| "--min count is not valid UTF-8".to_string())?;
            min = text
                .parse()
                .map_err(|_| format!("invalid --min count: {text}"))?;
        } else if arg.to_string_lossy().starts_with('-') && arg != "-" {
            return Err(format!(
                "unknown option '{}' (see --help for usage)",
                arg.to_string_lossy()
            ));
        } else {
            files.push(arg);
        }
    }
    Ok(Args { top, min, percent, files })
}

/// Share of `count` in `total`, as a percentage. An empty input has a share of 0.
fn percent_of(count: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        count as f64 * 100.0 / total as f64
    }
}

/// Reads a whole file, naming it in the error so the user knows which input failed.
fn read_file(path: &OsString) -> io::Result<Vec<u8>> {
    std::fs::read(path).map_err(|e| {
        io::Error::new(e.kind(), format!("{}: {e}", Path::new(path).display()))
    })
}

fn run() -> io::Result<()> {
    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    match info_request(&raw) {
        Some(Info::Help) => {
            write!(io::stdout().lock(), "{USAGE}")?;
            return Ok(());
        }
        Some(Info::Version) => {
            writeln!(io::stdout().lock(), "logtally {}", env!("CARGO_PKG_VERSION"))?;
            return Ok(());
        }
        None => {}
    }
    let args = parse_args(raw).map_err(|m| io::Error::new(io::ErrorKind::InvalidInput, m))?;
    let mut data = Vec::new();
    if args.files.is_empty() {
        io::stdin().read_to_end(&mut data)?;
    }
    for f in args.files {
        data.extend(read_file(&f)?);
        data.push(b'\n');
    }
    let text = String::from_utf8_lossy(&data);
    let rows = logtally::tally(text.lines());
    // The share is of all counted lines, so it is taken before --min and -n filter the rows.
    let total: usize = rows.iter().map(|(_, count)| count).sum();
    let mut out = io::stdout().lock();
    for (pattern, count) in rows
        .into_iter()
        .filter(|(_, count)| *count >= args.min)
        .take(args.top)
    {
        if args.percent {
            let share = percent_of(count, total);
            writeln!(out, "{count:>7}  {share:>5.1}%  {pattern}")?;
        } else {
            writeln!(out, "{count:>7}  {pattern}")?;
        }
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
            Ok(Args { top: TOP, min: 0, percent: false, files: vec![OsString::from("app.log")] })
        );
    }

    #[test]
    fn parses_percent_flag() {
        assert_eq!(
            parse(&["--percent", "-n", "3", "app.log"]),
            Ok(Args { top: 3, min: 0, percent: true, files: vec![OsString::from("app.log")] })
        );
        assert_eq!(parse(&["--percent"]).map(|a| a.percent), Ok(true));
        // The flag takes no value, so a following file name stays a file.
        assert_eq!(
            parse(&["--percent", "a.log"]),
            Ok(Args { top: TOP, min: 0, percent: true, files: vec![OsString::from("a.log")] })
        );
    }

    #[test]
    fn percent_is_share_of_total_and_zero_for_empty_input() {
        assert_eq!(percent_of(1, 4), 25.0);
        assert_eq!(percent_of(3, 3), 100.0);
        assert_eq!(percent_of(0, 0), 0.0);
        let rows = logtally::tally(["error 1", "ok", "error 2", "", "ok"]);
        let total: usize = rows.iter().map(|(_, c)| c).sum();
        assert_eq!(total, 4);
        assert_eq!(format!("{:.1}", percent_of(rows[0].1, total)), "50.0");
    }

    #[test]
    fn parses_min_count() {
        assert_eq!(
            parse(&["--min", "3", "-n", "5", "app.log"]),
            Ok(Args { top: 5, min: 3, percent: false, files: vec![OsString::from("app.log")] })
        );
        assert!(parse(&["--min"]).is_err());
        assert!(parse(&["--min", "-1"]).is_err());
        assert!(parse(&["--min", "few"]).is_err());
        // The value after --min is a count, not a flag.
        assert_eq!(info(&["--min", "--help"]), None);
    }

    #[test]
    fn parses_n_count_and_keeps_files() {
        assert_eq!(
            parse(&["-n", "5", "a.log", "b.log"]),
            Ok(Args {
                top: 5,
                min: 0,
                percent: false,
                files: vec![OsString::from("a.log"), OsString::from("b.log")],
            })
        );
        assert_eq!(parse(&["a.log", "-n", "0"]).map(|a| a.top), Ok(0));
    }

    #[test]
    fn unknown_option_is_an_error_not_a_file() {
        let err = parse(&["--frobnicate", "app.log"]).unwrap_err();
        assert!(err.contains("--frobnicate"), "message was: {err}");
        assert!(parse(&["-x"]).is_err());
        // A lone dash still means a file (standard input) and is not an option.
        assert_eq!(
            parse(&["-"]),
            Ok(Args { top: TOP, min: 0, percent: false, files: vec![OsString::from("-")] })
        );
    }

    #[test]
    fn rejects_missing_or_invalid_n_count() {
        assert!(parse(&["-n"]).is_err());
        assert!(parse(&["-n", "-3"]).is_err());
        assert!(parse(&["-n", "many"]).is_err());
    }

    fn info(args: &[&str]) -> Option<Info> {
        let owned: Vec<OsString> = args.iter().map(|s| OsString::from(*s)).collect();
        info_request(&owned)
    }

    #[test]
    fn help_and_version_flags_are_detected() {
        assert_eq!(info(&["--help"]), Some(Info::Help));
        assert_eq!(info(&["app.log", "-h"]), Some(Info::Help));
        assert_eq!(info(&["--version"]), Some(Info::Version));
        assert_eq!(info(&["-V", "app.log"]), Some(Info::Version));
    }

    #[test]
    fn unreadable_file_error_names_the_file() {
        let name = "definitely-missing-logtally-input.log";
        let err = read_file(&OsString::from(name)).unwrap_err();
        assert!(err.to_string().contains(name), "message was: {err}");
    }

    #[test]
    fn no_info_flag_means_normal_run() {
        assert_eq!(info(&[]), None);
        assert_eq!(info(&["-n", "5", "app.log"]), None);
        // The value after -n is a count, not a flag.
        assert_eq!(info(&["-n", "--help"]), None);
    }
}

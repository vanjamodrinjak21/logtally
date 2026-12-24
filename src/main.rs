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

fn run() -> io::Result<()> {
    let mut data = Vec::new();
    let files: Vec<_> = std::env::args_os().skip(1).collect();
    if files.is_empty() {
        io::stdin().read_to_end(&mut data)?;
    }
    for f in files {
        data.extend(std::fs::read(f)?);
        data.push(b'\n');
    }
    let text = String::from_utf8_lossy(&data);
    let mut out = io::stdout().lock();
    for (pattern, count) in logtally::tally(text.lines()).into_iter().take(TOP) {
        writeln!(out, "{count:>7}  {pattern}")?;
    }
    Ok(())
}

mod format;
mod mounts;

use std::env;
use std::io::{self, Write};
use std::path::PathBuf;

use format::render_table;
use mounts::{filter_entries, read_mounts};

struct Config {
    fstype: Option<String>,
    option: Option<String>,
    file: PathBuf,
    no_header: bool,
}

enum Parsed {
    Run(Config),
    Help(String),
}

fn usage(program: &str) -> String {
    format!("Usage: {program} [--type FS] [--option OPT] [--file PATH] [--no-header]\n")
}

fn next_value<I>(args: &mut I, flag: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    args.next()
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_args<I>(args: I) -> Result<Parsed, String>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let program = args.next().unwrap_or_else(|| "mounts".to_string());
    let mut config = Config {
        fstype: None,
        option: None,
        file: PathBuf::from("/proc/mounts"),
        no_header: false,
    };
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--type" => config.fstype = Some(next_value(&mut args, "--type")?),
            "--option" => config.option = Some(next_value(&mut args, "--option")?),
            "--file" => config.file = PathBuf::from(next_value(&mut args, "--file")?),
            "--no-header" => config.no_header = true,
            "-h" | "--help" => return Ok(Parsed::Help(usage(&program))),
            other => return Err(format!("unknown argument: {other}\n{}", usage(&program))),
        }
    }
    Ok(Parsed::Run(config))
}

fn run(config: Config, output: &mut dyn Write) -> Result<(), String> {
    let entries = read_mounts(&config.file)
        .map_err(|error| format!("cannot read {}: {error}", config.file.display()))?;
    let filtered = filter_entries(
        &entries,
        config.fstype.as_deref(),
        config.option.as_deref(),
    );
    let table = render_table(&filtered, !config.no_header);
    output
        .write_all(table.as_bytes())
        .map_err(|error| format!("cannot write output: {error}"))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let program = args.first().cloned().unwrap_or_else(|| "mounts".to_string());
    match parse_args(args) {
        Ok(Parsed::Run(config)) => {
            let stdout = io::stdout();
            let mut handle = stdout.lock();
            if let Err(error) = run(config, &mut handle) {
                eprintln!("{error}");
                std::process::exit(2);
            }
        }
        Ok(Parsed::Help(text)) => {
            print!("{text}");
        }
        Err(error) => {
            eprintln!("{error}");
            eprintln!("{}", usage(&program));
            std::process::exit(2);
        }
    }
}

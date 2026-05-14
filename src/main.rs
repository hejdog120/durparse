use std::env;
use std::process::ExitCode;

use durparse::{convert, parse_duration};

fn usage() -> &'static str {
    r#"Usage: durparse <duration> [--to sec|min|hour|day]

Examples:
  durparse 1h30m --to sec
  durparse 2d4h --to hour
"#
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprint!("{}", usage());
        return ExitCode::from(2);
    }

    if args[0] == "-h" || args[0] == "--help" {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }

    let input = &args[0];
    let mut target = "sec";
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--to" => {
                index += 1;
                if index >= args.len() {
                    eprintln!("error: --to needs a unit");
                    return ExitCode::from(2);
                }
                target = &args[index];
            }
            "-h" | "--help" => {
                print!("{}", usage());
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("error: unknown option {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }

    let seconds = match parse_duration(input) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };

    match convert(seconds, target) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

use std::env;
use std::process::ExitCode;

mod eip55;
mod keccak;

fn print_usage() {
    let bin = env!("CARGO_PKG_NAME");
    println!("Usage:");
    println!("  {bin} checksum <address>");
    println!("  {bin} validate <address>");
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return ExitCode::from(2);
    };

    match command.as_str() {
        "checksum" => {
            let Some(address) = args.next() else {
                eprintln!("error: checksum requires an address");
                return ExitCode::from(2);
            };
            match eip55::checksum(&address) {
                Ok(value) => {
                    println!("{value}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        "validate" => {
            let Some(address) = args.next() else {
                eprintln!("error: validate requires an address");
                return ExitCode::from(2);
            };
            match eip55::validate(&address) {
                Ok(true) => {
                    println!("valid");
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    println!("invalid");
                    ExitCode::from(1)
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    ExitCode::from(2)
                }
            }
        }
        "-h" | "--help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("error: unknown command {other}");
            ExitCode::from(2)
        }
    }
}

use std::env;
use std::process::ExitCode;

use serde::Serialize;
use skoda::Client;

const USAGE: &str = "Usage: skoda <command> [arguments]

Commands:
  vehicle --vin=VIN            Show all available vehicle data
  charging --vin=VIN           Show charging status
  ac --vin=VIN                 Show air-conditioning status
  operations --vin=VIN         Show remote operations the vehicle supports

Environment variables:
  SKODA_API_KEY                API key created in the MySkoda app
  SKODA_VIN                    Default VIN (used when --vin is not provided)
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprint!("{USAGE}");
        return ExitCode::FAILURE;
    };
    let rest = &args[1..];

    let result = match command.as_str() {
        "vehicle" | "info" => run(rest, "vehicle", |client, vin| client.vehicle(vin, &[])),
        "charging" => run(rest, "charging", Client::charging),
        "ac" => run(rest, "air conditioning", Client::air_conditioning),
        "operations" => run(rest, "operations", Client::operations),
        "help" | "-h" | "--help" => {
            eprint!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => Err(format!("unknown command: {command}\n\n{USAGE}")),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run<T, F>(args: &[String], name: &str, read: F) -> Result<(), String>
where
    T: Serialize,
    F: FnOnce(&Client, &str) -> Result<T, skoda::Error>,
{
    let api_key = env::var("SKODA_API_KEY").unwrap_or_default();
    if api_key.trim().is_empty() {
        return Err("SKODA_API_KEY is required; create a key in the MySkoda app".to_owned());
    }
    let vin = flag_or_env(args, "vin", "SKODA_VIN")
        .filter(|vin| !vin.is_empty())
        .ok_or("VIN required (use --vin or SKODA_VIN)")?;

    let client = Client::new(api_key).map_err(|err| format!("client: {err}"))?;
    let value = read(&client, &vin).map_err(|err| format!("{name}: {err}"))?;
    let json =
        serde_json::to_string_pretty(&value).map_err(|err| format!("encoding output: {err}"))?;
    println!("{json}");
    Ok(())
}

/// Accepts `--name=value`, `-name=value`, and `--name value`.
fn flag_or_env(args: &[String], name: &str, env_name: &str) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(flag) = arg.strip_prefix("--").or_else(|| arg.strip_prefix('-')) else {
            continue;
        };
        if let Some(value) = flag
            .strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
        {
            return Some(value.to_owned());
        }
        if flag == name {
            return iter.next().cloned();
        }
    }
    env::var(env_name).ok()
}

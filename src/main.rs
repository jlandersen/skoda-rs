use std::error::Error;
use std::process::ExitCode;
use std::{env, fs, io};

use serde::Serialize;
use skoda::{ChargingCurrent, ChargingProfile, Client, ResponseMetadata};

const USAGE: &str = "Usage: skoda <command> [arguments]

Commands:
  vehicle --vin=VIN            Show all available vehicle data
  charging --vin=VIN           Show charging status
  ac --vin=VIN                 Show air-conditioning status
  operations --vin=VIN         Show remote operations the vehicle supports

Commands that change settings (they wake the vehicle):
  set-charge-mode --vin=VIN --mode=MODE
                               Set the charge mode, e.g. MANUAL or TIMER
  set-charge-limit --vin=VIN --percent=N
                               Set the target state of charge
  set-charging-current --vin=VIN (--current=REDUCED|MAXIMUM | --ampere=N)
                               Set the charging current
  update-charging-profile --vin=VIN --file=PATH
                               Replace a charging profile with the JSON in PATH
                               (use - for stdin)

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
        "set-charge-mode" => write(rest, "set charge mode", |client, vin| {
            let mode = flag(rest, "mode").ok_or("--mode is required")?;
            Ok(client.set_charge_mode(vin, &mode)?)
        }),
        "set-charge-limit" => write(rest, "set charge limit", |client, vin| {
            let percent = flag(rest, "percent")
                .and_then(|value| value.parse().ok())
                .ok_or("--percent must be a number between 1 and 100")?;
            Ok(client.set_charging_limit(vin, percent)?)
        }),
        "set-charging-current" => write(rest, "set charging current", |client, vin| {
            let current = match (flag(rest, "current"), flag(rest, "ampere")) {
                (Some(level), None) => ChargingCurrent::Level(level),
                (None, Some(ampere)) => ChargingCurrent::MaxAmpere(
                    ampere.parse().map_err(|_| "--ampere must be a number")?,
                ),
                _ => return Err("set exactly one of --current and --ampere".into()),
            };
            Ok(client.set_charging_current(vin, &current)?)
        }),
        "update-charging-profile" => write(rest, "update charging profile", |client, vin| {
            let path = flag(rest, "file").ok_or("--file is required")?;
            let data = if path == "-" {
                io::read_to_string(io::stdin())?
            } else {
                fs::read_to_string(&path)?
            };
            let profile: ChargingProfile = serde_json::from_str(&data)?;
            Ok(client.update_charging_profile(vin, &profile)?)
        }),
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
    let (client, vin) = client_and_vin(args)?;
    let value = read(&client, &vin).map_err(|err| format!("{name}: {err}"))?;
    let json =
        serde_json::to_string_pretty(&value).map_err(|err| format!("encoding output: {err}"))?;
    println!("{json}");
    Ok(())
}

fn write<F>(args: &[String], name: &str, send: F) -> Result<(), String>
where
    F: FnOnce(&Client, &str) -> Result<ResponseMetadata, Box<dyn Error>>,
{
    let (client, vin) = client_and_vin(args)?;
    let metadata = send(&client, &vin).map_err(|err| format!("{name}: {err}"))?;
    println!("Request accepted. Read the vehicle again later to confirm the change.");
    if let Some(remaining) = metadata.rate_limit_remaining {
        println!("Requests remaining: {remaining}");
    }
    Ok(())
}

fn client_and_vin(args: &[String]) -> Result<(Client, String), String> {
    let api_key = env::var("SKODA_API_KEY").unwrap_or_default();
    if api_key.trim().is_empty() {
        return Err("SKODA_API_KEY is required; create a key in the MySkoda app".to_owned());
    }
    let vin = flag_or_env(args, "vin", "SKODA_VIN")
        .filter(|vin| !vin.is_empty())
        .ok_or("VIN required (use --vin or SKODA_VIN)")?;

    let client = Client::new(api_key).map_err(|err| format!("client: {err}"))?;
    Ok((client, vin))
}

fn flag(args: &[String], name: &str) -> Option<String> {
    flag_or_env(args, name, "")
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

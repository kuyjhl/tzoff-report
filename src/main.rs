use std::env;
use tzoff::{describe, parse_instant, supported_zones};

fn usage() -> String {
    format!(
        "usage: tzoff ZONE... --at YYYY-MM-DDTHH:MMZ\n\nsupported zones: {}\n",
        supported_zones()
    )
}

fn run() -> Result<(), String> {
    let mut zones = Vec::new();
    let mut at = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", usage());
                return Ok(());
            }
            "--at" | "-a" => {
                let value = args.next().ok_or_else(|| "--at requires a value".to_string())?;
                if at.is_some() {
                    return Err("--at supplied more than once".to_string());
                }
                at = Some(value);
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => zones.push(arg),
        }
    }
    if zones.is_empty() {
        return Err(format!("no zones supplied\n{}", usage()));
    }
    let at = at.ok_or_else(|| "--at is required".to_string())?;
    let instant = parse_instant(&at)?;
    for zone in zones {
        println!("{}", describe(&zone, instant)?);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

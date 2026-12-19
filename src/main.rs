use std::process::ExitCode;

use ara1963::grafico::grafico_svg;
use ara1963::json::{get_number, get_string};
use ara1963::nucleo::{demo_input, output_json, plan, Input};
use ara1963::web::serve;

fn run(args: &[String]) -> Result<(), String> {
    let mut filtered: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" {
            match args.get(i + 1).map(|s| s.as_str()) {
                Some("en") | Some("pt") | Some("es") => i += 2,
                _ => return Err("--lang must be en, pt or es".into()),
            }
        } else {
            filtered.push(args[i].clone());
            i += 1;
        }
    }
    let args = filtered;
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1963 1.0.0"),
        Some("demo") => println!("{}", output_json(&plan(&demo_input())?)),
        Some("curry") => {
            let path = args.get(1).ok_or("usage: ara1963 curry <file.json>")?;
            let body = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            let input = Input {
                base: get_string(&body, "base").unwrap_or_default(),
                servings: get_number(&body, "servings").unwrap_or(0.0),
                heat: get_number(&body, "heat").unwrap_or(0.0),
                tempering: get_string(&body, "tempering").unwrap_or_default(),
            };
            println!("{}", output_json(&plan(&input)?));
        }
        Some("grafico") => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).map_err(|e| e.to_string())?;
        }
        Some("serve") => serve().map_err(|e| e.to_string())?,
        _ => return Err("usage: ara1963 demo|curry <file.json>|grafico [path]|serve|--version".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

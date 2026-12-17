use std::process::ExitCode;

use ara1087::grafico::grafico_svg;
use ara1087::nucleo::{demo_bairros, parse_bairros, relatorio_json};
use ara1087::web;

fn titulo(lang: &str) -> &'static str {
    match lang {
        "pt" => "Atlas de Iluminação Pública",
        "es" => "Atlas de Alumbrado Público",
        _ => "Public Lighting Atlas",
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en";
    let mut pos: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() {
            lang = match args[i + 1].as_str() { "pt" => "pt", "es" => "es", _ => "en" };
            i += 2;
        } else {
            pos.push(args[i].as_str());
            i += 1;
        }
    }
    match pos.first().copied() {
        Some("--version") | Some("version") => { println!("ara1087 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => {
            eprintln!("ARA 1087 · {}", titulo(lang));
            println!("{}", relatorio_json(&demo_bairros()));
            ExitCode::SUCCESS
        }
        Some("atlas") => {
            let caminho = match pos.get(1) { Some(c) => *c, None => {
                eprintln!("usage: ara1087 atlas <bairros.json>"); return ExitCode::FAILURE; } };
            match std::fs::read_to_string(caminho).map_err(|e| e.to_string())
                .and_then(|t| parse_bairros(&t)) {
                Ok(b) => { println!("{}", relatorio_json(&b)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let destino = pos.get(1).copied().unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg(&demo_bairros())) {
                Ok(()) => { println!("grafico: {}", destino); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        Some("serve") => match web::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
        },
        _ => {
            println!("ARA 1087 · {} 1.0.0\nusage: ara1087 <demo|atlas <file>|grafico [file]|serve|--version> [--lang en|pt|es]",
                     titulo(lang));
            ExitCode::SUCCESS
        }
    }
}

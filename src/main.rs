use ara1267::grafico::grafico_svg;
use ara1267::json::parse_teams;
use ara1267::nucleo::{analyze, demo, Summary};
use std::process::ExitCode;

fn show(s: &Summary, lang: &str) {
    let title = match lang { "pt" => "Painel de Equipes", "es" => "Panel de Equipos", _ => "Team Dashboard" };
    println!("ARA 1267 — {} (demo, 2026-12-17)", title);
    for i in &s.items {
        println!("- {:<8} {:>2} people  {:>5.1}%  {:<9} done {} / goal {}",
            i.team.name, i.team.members, i.attainment_pct, i.status, i.team.done, i.team.goal);
    }
    println!("{} people · overall {:.1}% · {}/{} teams on track · best {}",
        s.people, s.overall_pct, s.on_track, s.teams, s.best);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1267 1.0.0"),
        "demo" => show(&demo(), lang),
        "painel" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1267 painel exemplo/equipes.json");
                return ExitCode::from(2);
            };
            let raw = match std::fs::read_to_string(path) {
                Ok(r) => r, Err(e) => { eprintln!("{}", e); return ExitCode::FAILURE; }
            };
            match parse_teams(&raw).and_then(|t| analyze(&t)) {
                Ok(s) => show(&s, lang),
                Err(e) => { eprintln!("error: {}", e); return ExitCode::FAILURE; }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Err(e) = std::fs::write(out, grafico_svg()) {
                eprintln!("{}", e); return ExitCode::FAILURE;
            }
            println!("wrote {}", out);
        }
        "serve" => {
            if let Err(e) = ara1267::web::serve() {
                eprintln!("{}", e); return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("commands: demo | painel <file> | grafico [out] | serve | --version [--lang en|pt|es]");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

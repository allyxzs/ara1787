use ara1787::grafico::grafico_svg;
use ara1787::nucleo::{compute, demo_input, parse_input, Report};
use ara1787::web::serve;
use std::process::ExitCode;
fn print_report(r: &Report) {
    println!("ARA 1787 Stadium and Arena Atlas");
    println!("  occupancy_pct: {}", r.occupancy_pct);
    println!("  empty_seats: {}", r.empty_seats);
    println!("  age_years: {}", r.age_years);
    println!("  pitch_area: {}", r.pitch_area);
    println!("  capacity_k: {}", r.capacity_k);
}
fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        let lang = args.get(i + 1).cloned().unwrap_or_default();
        if !["en", "pt", "es"].contains(&lang.as_str()) { eprintln!("error: --lang must be en|pt|es"); return ExitCode::FAILURE; }
        args.drain(i..=(i + 1).min(args.len() - 1));
    }
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1787 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&compute(demo_input()).unwrap()); ExitCode::SUCCESS }
        Some("atlas") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1787 atlas <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => match compute(parse_input(&text)) {
                    Ok(r) => { print_report(&r); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
                },
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1787 <demo|atlas <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}

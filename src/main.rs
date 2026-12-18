
use ara1859::grafico::grafico_svg;
use ara1859::json::parse;
use ara1859::nucleo::{demo, plan, resultado_json};
use ara1859::web::serve;

fn main() {
    let args: Vec<String> = std::env::args().skip(1)
        .filter(|a| !a.starts_with("--lang")).collect();
    // drop a bare language value left after --lang filtering
    let args: Vec<String> = args.into_iter()
        .filter(|a| !matches!(a.as_str(), "en" | "pt" | "es") || a == "serve").collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => println!("ara1859 1.0.0"),
        Some("demo") => println!("{}", resultado_json(&demo())),
        Some("plan") => {
            let path = args.get(1).expect("usage: plan <file.json>");
            let src = std::fs::read_to_string(path).expect("read input file");
            let value = parse(&src).expect("valid JSON input");
            println!("{}", resultado_json(&plan(&value)));
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => std::fs::write(path, svg).expect("write chart"),
                None => print!("{}", svg),
            }
        }
        Some("serve") => serve(),
        _ => {
            eprintln!("ARA 1859 Island Hopping Planner\nusage: ara1859 demo | plan <file.json> | grafico [path] | serve | --version");
            std::process::exit(2);
        }
    }
}

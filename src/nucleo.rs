
use crate::json::{escape, num, parse, Value};

pub struct Resultado {
    pub summary: Vec<(String, f64)>,
    pub items: Vec<(String, f64, String)>,
    pub warnings: Vec<String>,
}

pub const DEMO_INPUT: &str = "{\"budget\": 900, \"buffer_min\": 45, \"items\": [{\"from\": \"Mainland port\", \"to\": \"Ilha Verde\", \"ferry_min\": 55, \"stay_nights\": 3, \"cost\": 180}, {\"from\": \"Ilha Verde\", \"to\": \"Porto Azul\", \"ferry_min\": 80, \"stay_nights\": 2, \"cost\": 150}, {\"from\": \"Porto Azul\", \"to\": \"Farol Island\", \"ferry_min\": 140, \"stay_nights\": 4, \"cost\": 260}, {\"from\": \"Farol Island\", \"to\": \"Baía Serena\", \"ferry_min\": 65, \"stay_nights\": 2, \"cost\": 140}, {\"from\": \"Baía Serena\", \"to\": \"Mainland port\", \"ferry_min\": 95, \"stay_nights\": 1, \"cost\": 120}]}";

pub fn demo() -> Resultado {
    plan(&parse(DEMO_INPUT).expect("demo input"))
}

pub fn resultado_json(r: &Resultado) -> String {
    let summary: Vec<String> = r.summary.iter()
        .map(|(k, v)| format!("\"{}\":{}", k, num(*v))).collect();
    let items: Vec<String> = r.items.iter()
        .map(|(name, value, detail)| format!(
            "{{\"name\":\"{}\",\"value\":{},\"detail\":\"{}\"}}",
            escape(name), num(*value), escape(detail))).collect();
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!("{{\"agent\":\"ara1859\",\"summary\":{{{}}},\"items\":[{}],\"warnings\":[{}]}}",
        summary.join(","), items.join(","), warnings.join(","))
}

pub fn demo_json() -> String {
    format!("{{\"input\":{},\"result\":{}}}", DEMO_INPUT, resultado_json(&demo()))
}

use crate::json::{pyfloat, r2};

pub fn plan(input: &Value) -> Resultado {
    let items = input.items();
    let budget = input.f("budget", 900.0);
    let buffer = input.f("buffer_min", 45.0);
    let ferry: f64 = items.iter().map(|i| i.f("ferry_min", 0.0)).sum();
    let nights: f64 = items.iter().map(|i| i.f("stay_nights", 0.0)).sum();
    let cost: f64 = items.iter().map(|i| i.f("cost", 0.0)).sum();
    let longest = items.iter().map(|i| i.f("ferry_min", 0.0)).fold(0.0, f64::max);
    let summary = vec![
        ("hops".into(), items.len() as f64),
        ("total_ferry_min".into(), ferry.round()),
        ("total_nights".into(), nights.round()),
        ("total_cost".into(), r2(cost)),
        ("cost_per_night".into(), if nights > 0.0 { r2(cost / nights) } else { 0.0 }),
        ("budget_left".into(), r2(budget - cost)),
        ("longest_hop_min".into(), longest.round()),
        ("buffer_total_min".into(), (items.len() as f64 * buffer).round()),
    ];
    let mut warnings = Vec::new();
    if cost > budget { warnings.push("over_budget".into()); }
    if items.iter().filter(|i| i.f("stay_nights", 0.0) <= 1.0).count() >= 2 {
        warnings.push("rushed_stays".into());
    }
    if longest > 240.0 { warnings.push("long_ferry".into()); }
    let rows = items.iter().map(|i| (
        format!("{} → {}", i.s("from"), i.s("to")),
        i.f("ferry_min", 0.0).round(),
        format!("{} 🌙 · {}", num(i.f("stay_nights", 0.0).round()), pyfloat(r2(i.f("cost", 0.0)))),
    )).collect();
    Resultado { summary, items: rows, warnings }
}

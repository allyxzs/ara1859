
use crate::nucleo::demo;

/// Deterministic chart SVG generated from the demo result.
pub fn grafico_svg() -> String {
    let r = demo();
    let max = r.items.iter().map(|(_, v, _)| v.abs()).fold(1.0_f64, f64::max);
    let height = 90 + r.items.len() * 46;
    let mut bars = String::new();
    for (i, (name, value, detail)) in r.items.iter().enumerate() {
        let y = 70 + i * 46;
        let w = (value.abs() / max * 480.0).max(8.0);
        bars.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#e8ecf3\" font-size=\"15\">{}</text>\
             <rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"#22d3ee\"/>\
             <text x=\"{:.1}\" y=\"{}\" fill=\"#c6cdd9\" font-size=\"14\">{}</text>",
            y + 20, name, y, w, 308.0 + w, y + 19, detail));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"{}\" viewBox=\"0 0 880 {}\">\
             <rect width=\"880\" height=\"{}\" fill=\"#0b0e14\"/>\
             <text x=\"24\" y=\"40\" fill=\"#22d3ee\" font-size=\"24\" font-weight=\"bold\">ARA 1859 — Island Hopping Planner</text>{}</svg>\n",
            height, height, height, bars)
}

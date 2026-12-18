
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json::parse;
use crate::nucleo::{demo_json, plan, resultado_json};

pub const PORTA: u16 = 18590;
pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1859 — Island Hopping Planner</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;color:#f2f4f8;
background:radial-gradient(900px 500px at 85% -10%,#22d3ee33,transparent 60%),radial-gradient(700px 420px at -10% 110%,#60a5fa2b,transparent 60%),#0b0e14;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,4.6vw,46px);margin:2px 0 6px;letter-spacing:-.02em}
h1 .num{color:#22d3ee} .slogan{color:#c6cdd9;max-width:640px;margin:0;font-size:17px}
.pill{display:inline-block;padding:5px 12px;border:1px solid #22d3ee88;border-radius:999px;color:#22d3ee;font-size:13px;font-weight:650}
.langbar{display:flex;gap:6px;flex-wrap:wrap} .langbar button{background:rgba(255,255,255,.06);color:#e8ecf3;border:1px solid rgba(255,255,255,.18);
padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700} .langbar button.on{background:#22d3ee;color:#11131a;border-color:#22d3ee}
.grid{display:grid;gap:18px;margin-top:20px}
body.layout-a .grid{grid-template-columns:1.05fr .95fr} body.layout-b .grid{grid-template-columns:1fr 1fr}
body.layout-b .hero-card{grid-column:1/-1} body.layout-c .grid{grid-template-columns:.95fr 1.05fr}
body.layout-c .hero-card{grid-column:1/-1;order:3} body.layout-d .wrap{max-width:980px}
body.layout-d .grid{grid-template-columns:1fr} body.layout-e .grid{grid-template-columns:.95fr 1.05fr}
body.layout-e .hero-card{order:2}
@media(max-width:820px){.grid{grid-template-columns:1fr!important}}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.12);border-radius:22px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.card h2{margin:0 0 12px;font-size:19px} .hero-art{width:100%;height:auto;display:block}
.node{cursor:pointer;transition:opacity .2s} .node:hover,.node.active{filter:brightness(1.35)}
.hint{color:#9aa6b8;font-size:14px;margin:8px 0 0} .sel{color:#22d3ee;font-weight:700}
.fields{display:flex;flex-wrap:wrap;gap:12px} .field{flex:1 1 150px;display:flex;flex-direction:column;gap:6px;font-size:14px;color:#c6cdd9}
input,textarea{background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.16);border-radius:12px;color:#fff;padding:10px 12px;font:inherit}
textarea{width:100%;min-height:190px;font-family:ui-monospace,monospace;font-size:13px;margin-top:12px}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:14px}
button.act{background:linear-gradient(135deg,#22d3ee,#60a5fa);color:#11131a;border:0;padding:12px 22px;border-radius:999px;font-weight:800;cursor:pointer;font-size:15px}
button.ghost{background:rgba(255,255,255,.07);color:#eef1f6;border:1px solid rgba(255,255,255,.2);padding:12px 20px;border-radius:999px;font-weight:700;cursor:pointer}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.1);border-radius:16px;padding:14px}
.metric b{display:block;font-size:30px;color:#22d3ee;letter-spacing:-.02em} .metric span{color:#b9c2d1;font-size:13px}
.bar-row{display:grid;grid-template-columns:minmax(110px,1.2fr) 2fr auto;gap:10px;align-items:center;margin:9px 0;font-size:14px}
.bar{height:14px;background:rgba(255,255,255,.09);border-radius:999px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#22d3ee,#60a5fa);border-radius:999px}
.warn{border-left:4px solid #60a5fa;background:rgba(255,255,255,.05);padding:10px 14px;border-radius:0 12px 12px 0;margin:9px 0}
.ok{color:#8ee6a8} footer{color:#8b96a9;font-size:13px;margin-top:22px;display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between}
</style></head>
<body class="layout-e"><div class="wrap">
<header><div><span class="pill">ARA 1859 · 127.0.0.1:18590</span>
<h1><span class="num">1859</span> <span data-i18n="title"></span></h1>
<p class="slogan" data-i18n="slogan"></p></div>
<nav class="langbar" aria-label="EN PT ES">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card hero-card"><svg class="hero-art" viewBox="0 0 430 260" role="img" aria-label="Island Hopping Planner"><path d="M55 185 Q97.5 55 140 110" fill="none" stroke="#22d3ee" stroke-width="3" stroke-dasharray="7 5"/><path d="M140 110 Q182.5 55 225 170" fill="none" stroke="#22d3ee" stroke-width="3" stroke-dasharray="7 5"/><path d="M225 170 Q267.5 25 310 80" fill="none" stroke="#22d3ee" stroke-width="3" stroke-dasharray="7 5"/><path d="M310 80 Q347.5 25 385 150" fill="none" stroke="#22d3ee" stroke-width="3" stroke-dasharray="7 5"/><g class="node" data-name="Mainland"><ellipse cx="55" cy="197" rx="34" ry="12" fill="rgba(34,211,238,.20)" stroke="#60a5fa" stroke-width="2"/><path d="M33 195 Q55 159 77 195" fill="#22d3ee" opacity=".85"/><text x="55" y="229" text-anchor="middle" fill="#e0f7ff" font-size="13">Mainland</text></g><g class="node" data-name="Ilha Verde"><ellipse cx="140" cy="122" rx="34" ry="12" fill="rgba(34,211,238,.20)" stroke="#60a5fa" stroke-width="2"/><path d="M118 120 Q140 84 162 120" fill="#22d3ee" opacity=".85"/><text x="140" y="154" text-anchor="middle" fill="#e0f7ff" font-size="13">Ilha Verde</text></g><g class="node" data-name="Porto Azul"><ellipse cx="225" cy="182" rx="34" ry="12" fill="rgba(34,211,238,.20)" stroke="#60a5fa" stroke-width="2"/><path d="M203 180 Q225 144 247 180" fill="#22d3ee" opacity=".85"/><text x="225" y="214" text-anchor="middle" fill="#e0f7ff" font-size="13">Porto Azul</text></g><g class="node" data-name="Farol"><ellipse cx="310" cy="92" rx="34" ry="12" fill="rgba(34,211,238,.20)" stroke="#60a5fa" stroke-width="2"/><path d="M288 90 Q310 54 332 90" fill="#22d3ee" opacity=".85"/><text x="310" y="124" text-anchor="middle" fill="#e0f7ff" font-size="13">Farol</text></g><g class="node" data-name="Baía Serena"><ellipse cx="385" cy="162" rx="34" ry="12" fill="rgba(34,211,238,.20)" stroke="#60a5fa" stroke-width="2"/><path d="M363 160 Q385 124 407 160" fill="#22d3ee" opacity=".85"/><text x="385" y="194" text-anchor="middle" fill="#e0f7ff" font-size="13">Baía Serena</text></g><path d="M15 232 q30 -12 60 0 t60 0 t60 0 t60 0 t60 0 t60 0" fill="none" stroke="#60a5fa" stroke-width="3" opacity=".6"/></svg>
<p class="hint"><span data-i18n="hero_hint"></span> <span class="sel" id="sel"></span></p>
<p class="hint" data-i18n="desc"></p></section>
<section class="card"><h2 data-i18n="params"></h2><div class="fields"><label class="field"><span data-i18n="p_budget"></span><input type="number" step="any" data-param="budget" value="900"></label><label class="field"><span data-i18n="p_buffer_min"></span><input type="number" step="any" data-param="buffer_min" value="45"></label></div>
<label class="hint" data-i18n="items"></label>
<textarea id="items" spellcheck="false">[
 {
  "from": "Mainland port",
  "to": "Ilha Verde",
  "ferry_min": 55,
  "stay_nights": 3,
  "cost": 180
 },
 {
  "from": "Ilha Verde",
  "to": "Porto Azul",
  "ferry_min": 80,
  "stay_nights": 2,
  "cost": 150
 },
 {
  "from": "Porto Azul",
  "to": "Farol Island",
  "ferry_min": 140,
  "stay_nights": 4,
  "cost": 260
 },
 {
  "from": "Farol Island",
  "to": "Baía Serena",
  "ferry_min": 65,
  "stay_nights": 2,
  "cost": 140
 },
 {
  "from": "Baía Serena",
  "to": "Mainland port",
  "ferry_min": 95,
  "stay_nights": 1,
  "cost": 120
 }
]</textarea>
<div class="btns"><button class="act" id="run" data-i18n="run"></button>
<button class="ghost" id="demo" data-i18n="demo"></button></div>
<p class="hint" id="err"></p></section>
<section class="card"><h2 data-i18n="summary"></h2><div class="metrics" id="metrics"></div>
<h2 style="margin-top:20px" data-i18n="breakdown"></h2><div id="bars"></div></section>
<section class="card"><h2 data-i18n="warnings"></h2><div id="warns"></div></section>
</div>
<footer><span data-i18n="local"></span><span>ARA 1859 · Rust · MIT</span></footer>
</div>
<script>
const I18N = /*I18N*/{"en": {"run": "Run plan", "demo": "Load demo", "items": "Items (JSON list)", "params": "Parameters", "results": "Results", "breakdown": "Breakdown", "warnings": "Warnings", "no_warnings": "No warnings for this plan.", "local": "Local only · 127.0.0.1 · no account, no cloud, no telemetry", "hero_hint": "Tap a highlighted element to inspect it.", "selected": "Selected", "invalid": "Invalid JSON in the items box.", "summary": "Summary", "lang": "Language", "title": "Island Hopping Planner", "slogan": "Ferry hops, nights per island and budget — arc by arc across the water.", "desc": "List each ferry hop with crossing time, nights you will stay and its cost; the planner totals time on the water, nights and spend, works out cost per night and budget left, and flags rushed one-night stays and very long crossings.", "p_budget": "Total budget", "p_buffer_min": "Buffer per hop (minutes)", "m_hops": "Ferry hops", "m_total_ferry_min": "Time on ferries (min)", "m_total_nights": "Total nights", "m_total_cost": "Total cost", "m_cost_per_night": "Cost per night", "m_budget_left": "Budget left", "m_longest_hop_min": "Longest crossing (min)", "m_buffer_total_min": "Total buffer (min)", "w_over_budget": "The plan is over budget — trim a hop or add funds.", "w_rushed_stays": "Two or more one-night stays — the trip may feel rushed.", "w_long_ferry": "A crossing over four hours — check cabins, food and seasickness plans."}, "pt": {"run": "Calcular plano", "demo": "Carregar demo", "items": "Itens (lista JSON)", "params": "Parâmetros", "results": "Resultados", "breakdown": "Detalhamento", "warnings": "Alertas", "no_warnings": "Nenhum alerta neste plano.", "local": "Somente local · 127.0.0.1 · sem conta, sem nuvem, sem telemetria", "hero_hint": "Toque num elemento destacado para inspecionar.", "selected": "Selecionado", "invalid": "JSON inválido na caixa de itens.", "summary": "Resumo", "lang": "Idioma", "title": "Planejador de Rota entre Ilhas", "slogan": "Travessias de balsa, noites por ilha e orçamento — arco a arco sobre a água.", "desc": "Liste cada travessia com tempo de balsa, noites de estadia e custo; o planejador soma tempo na água, noites e gasto, calcula custo por noite e orçamento restante e sinaliza estadias corridas de uma noite e travessias muito longas.", "p_budget": "Orçamento total", "p_buffer_min": "Folga por travessia (minutos)", "m_hops": "Travessias de balsa", "m_total_ferry_min": "Tempo em balsas (min)", "m_total_nights": "Noites no total", "m_total_cost": "Custo total", "m_cost_per_night": "Custo por noite", "m_budget_left": "Orçamento restante", "m_longest_hop_min": "Travessia mais longa (min)", "m_buffer_total_min": "Folga total (min)", "w_over_budget": "O plano passou do orçamento — corte uma travessia ou aumente a verba.", "w_rushed_stays": "Duas ou mais estadias de uma noite — a viagem pode ficar corrida.", "w_long_ferry": "Uma travessia acima de quatro horas — confira cabines, comida e enjoo."}, "es": {"run": "Calcular plan", "demo": "Cargar demo", "items": "Elementos (lista JSON)", "params": "Parámetros", "results": "Resultados", "breakdown": "Desglose", "warnings": "Avisos", "no_warnings": "Sin avisos en este plan.", "local": "Solo local · 127.0.0.1 · sin cuenta, sin nube, sin telemetría", "hero_hint": "Toca un elemento destacado para inspeccionarlo.", "selected": "Seleccionado", "invalid": "JSON no válido en la caja de elementos.", "summary": "Resumen", "lang": "Idioma", "title": "Planificador de Saltos entre Islas", "slogan": "Saltos en ferry, noches por isla y presupuesto — arco a arco sobre el agua.", "desc": "Lista cada salto con tiempo de ferry, noches de estadía y costo; el planificador suma tiempo en el agua, noches y gasto, calcula costo por noche y presupuesto restante y marca estadías apuradas de una noche y travesías muy largas.", "p_budget": "Presupuesto total", "p_buffer_min": "Margen por salto (minutos)", "m_hops": "Saltos en ferry", "m_total_ferry_min": "Tiempo en ferries (min)", "m_total_nights": "Noches en total", "m_total_cost": "Costo total", "m_cost_per_night": "Costo por noche", "m_budget_left": "Presupuesto restante", "m_longest_hop_min": "Travesía más larga (min)", "m_buffer_total_min": "Margen total (min)", "w_over_budget": "El plan supera el presupuesto — recorta un salto o aumenta los fondos.", "w_rushed_stays": "Dos o más estadías de una noche — el viaje puede sentirse apurado.", "w_long_ferry": "Una travesía de más de cuatro horas — revisa cabinas, comida y mareo."}}/*ENDI18N*/;
const KEY="ara1859-lang"; let lang=localStorage.getItem(KEY)||"en"; if(!I18N[lang]) lang="en";
let last=null;
function t(k){return I18N[lang][k]||k}
function applyLang(l){lang=l;localStorage.setItem(KEY,l);document.documentElement.lang=(l==="pt"?"pt-BR":l);
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=t(e.dataset.i18n));
 document.querySelectorAll(".langbar button").forEach(b=>b.classList.toggle("on",b.dataset.lang===l));
 if(last) render(last);}
document.querySelectorAll(".langbar button").forEach(b=>b.onclick=()=>applyLang(b.dataset.lang));
document.querySelectorAll(".node").forEach(n=>n.addEventListener("click",()=>{
 document.querySelectorAll(".node").forEach(x=>x.classList.remove("active"));n.classList.add("active");
 document.getElementById("sel").textContent=t("selected")+": "+n.dataset.name;}));
function render(r){last=r;
 document.getElementById("metrics").innerHTML=Object.entries(r.summary).map(([k,v])=>
  '<div class="metric"><b>'+v+'</b><span>'+t("m_"+k)+'</span></div>').join("");
 const max=Math.max(1,...r.items.map(i=>Math.abs(i.value)));
 document.getElementById("bars").innerHTML=r.items.map(i=>
  '<div class="bar-row"><span>'+i.name+'</span><div class="bar"><i style="width:'+Math.max(3,Math.abs(i.value)/max*100)+'%"></i></div><span>'+i.detail+'</span></div>').join("");
 document.getElementById("warns").innerHTML=r.warnings.length?
  r.warnings.map(w=>'<div class="warn">'+t("w_"+w)+'</div>').join(""):
  '<p class="ok">'+t("no_warnings")+'</p>';}
async function runDemo(){const r=await fetch("/api/demo");const d=await r.json();
 document.getElementById("items").value=JSON.stringify(d.input.items,null,1);
 document.querySelectorAll("[data-param]").forEach(inp=>{if(d.input[inp.dataset.param]!==undefined)inp.value=d.input[inp.dataset.param]});
 render(d.result);}
document.getElementById("demo").onclick=runDemo;
document.getElementById("run").onclick=async()=>{
 let items; try{items=JSON.parse(document.getElementById("items").value)}catch(e){
  document.getElementById("err").textContent=t("invalid");return}
 document.getElementById("err").textContent="";
 const body={items}; document.querySelectorAll("[data-param]").forEach(inp=>body[inp.dataset.param]=parseFloat(inp.value));
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
 render(await r.json());};
applyLang(lang); runDemo();
</script></body></html>
"##;

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1859\",\"porta\":{}}}", PORTA)
}

fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
    let _ = stream.write_all(resp.as_bytes());
}

pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORTA)).expect("bind 127.0.0.1");
    println!("ARA 1859 Island Hopping Planner at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(he) = header_end {
                        if buf.len() >= he + content_length { break; }
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA),
            ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json", &health_json()),
            ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &demo_json()),
            ("POST", "/api/plan") => match parse(body) {
                Ok(v) => respond(&mut stream, "200 OK", "application/json", &resultado_json(&plan(&v))),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            },
            _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
        }
    }
}

//! Trilingual page + local HTTP API (127.0.0.1 only, std only).
pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1787 — Stadium and Arena Atlas</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 520px at 88% -10%,#f8717133,transparent),radial-gradient(700px 500px at -10% 110%,#f8717122,transparent),#0a0f14;color:#f8fafc;min-height:100vh}
.wrap{max-width:1140px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,48px);margin:4px 0;line-height:1.05}.sub{color:#cbd5e1;max-width:660px;line-height:1.55}
.badge{color:#f87171;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.07);padding:5px;border-radius:999px;backdrop-filter:blur(12px);flex-wrap:wrap}
.langs button{border:0;background:transparent;color:#f8fafc;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#111827}
.card{background:rgba(15,23,42,.72);border:1px solid #f8717155;border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45);min-width:0}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1fr 1fr}@media(max-width:840px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.09);border-radius:18px;padding:16px;min-width:0}
.metric b{font-size:clamp(22px,3.6vw,34px);display:block;color:#f87171;overflow-wrap:anywhere}
.metric span,.fld span{color:#cbd5e1;font-size:13px;line-height:1.35}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 140px;min-width:0}
input{background:#0a0f14;border:1px solid #f8717166;color:#f8fafc;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#f87171;color:#111827;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f87171;border:1px solid #f87171;border-radius:999px;padding:12px 22px;font-weight:700;cursor:pointer}
.chips{display:flex;flex-wrap:wrap;gap:10px;margin-top:14px}
.chip{background:#f871711f;border:1px solid #f8717166;border-radius:999px;padding:9px 15px;font-weight:600}
.note{color:#cbd5e1;line-height:1.55}footer{color:#94a3b8;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1787</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><svg viewBox="0 0 700 380" role="img"><ellipse cx="350" cy="190" rx="320" ry="165" fill="none" stroke="#f87171" stroke-width="10" opacity="0.95"/><ellipse cx="350" cy="190" rx="278" ry="141" fill="none" stroke="#f87171" stroke-width="9" opacity="0.82"/><ellipse cx="350" cy="190" rx="236" ry="117" fill="none" stroke="#f87171" stroke-width="8" opacity="0.69"/><ellipse cx="350" cy="190" rx="194" ry="93" fill="none" stroke="#f87171" stroke-width="7" opacity="0.56"/><ellipse cx="350" cy="190" rx="152" ry="69" fill="none" stroke="#f87171" stroke-width="6" opacity="0.43"/><rect x="235" y="140" width="230" height="100" rx="8" fill="#14532d" stroke="#ecfdf5" stroke-width="2"/><line x1="350" y1="140" x2="350" y2="240" stroke="#ecfdf5" stroke-width="2"/><circle cx="350" cy="190" r="26" fill="none" stroke="#ecfdf5" stroke-width="2"/><circle cx="350" cy="52" r="7" fill="#fff"/><circle cx="92" cy="190" r="7" fill="#fff"/><circle cx="608" cy="190" r="7" fill="#fff"/><circle cx="350" cy="328" r="7" fill="#fff"/></svg><div class="metrics" id="metrics"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_capacity"></span><input id="f_capacity" type="number" step="1" value="88966"></label><label class="fld"><span data-i18n="in_attendance"></span><input id="f_attendance" type="number" step="1" value="76543"></label><label class="fld"><span data-i18n="in_opened"></span><input id="f_opened" type="number" step="1" value="2021"></label><label class="fld"><span data-i18n="in_pitch_length"></span><input id="f_pitch_length" type="number" step="1" value="105"></label><label class="fld"><span data-i18n="in_pitch_width"></span><input id="f_pitch_width" type="number" step="1" value="68"></label><button class="go" type="submit" data-i18n="calculate"></button><button class="ghost" type="button" id="demoBtn" data-i18n="demo"></button></form>
<h3 data-i18n="result"></h3><div class="metrics" id="rows"></div>
<p class="note" data-i18n="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="highlights"></h2><div class="chips"><span class="chip" data-i18n="chip0"></span><span class="chip" data-i18n="chip1"></span><span class="chip" data-i18n="chip2"></span><span class="chip" data-i18n="chip3"></span><span class="chip" data-i18n="chip4"></span></div></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Stadium and Arena Atlas", "subtitle": "Compare famous stadiums and arenas by capacity, occupancy, age and pitch footprint.", "hero": "Stadium bowl, from above", "note": "Capacities change with configuration and safety rules; demo figures are approximate and labelled as such. Check the venue for official numbers.", "footer": "ARA 1787 · 127.0.0.1:17870 · local only, no data leaves this machine", "calculate": "Calculate", "result": "Result", "demo": "Load demo", "highlights": "Highlights", "error": "Please check the values and try again.", "in_capacity": "Capacity (seats)", "in_attendance": "Attendance", "in_opened": "Year opened", "in_pitch_length": "Pitch length (m)", "in_pitch_width": "Pitch width (m)", "out_occupancy_pct": "Occupancy", "out_empty_seats": "Empty seats", "out_age_years": "Age in 2026", "out_pitch_area": "Pitch area", "out_capacity_k": "Capacity (thousands)", "chip0": "Maracanã · Rio", "chip1": "Wembley · London", "chip2": "Camp Nou · Barcelona", "chip3": "Azteca · Mexico City", "chip4": "Lusail · Lusail"}, "pt": {"title": "Stadium and Arena Atlas", "subtitle": "Compare estádios e arenas famosos por capacidade, ocupação, idade e área do gramado.", "hero": "A tigela do estádio, vista de cima", "note": "Capacidades mudam com configuração e regras de segurança; os números da demo são aproximados e marcados assim. Confira o local para números oficiais.", "footer": "ARA 1787 · 127.0.0.1:17870 · só local, nenhum dado sai desta máquina", "calculate": "Calcular", "result": "Resultado", "demo": "Carregar demo", "highlights": "Destaques", "error": "Confira os valores e tente de novo.", "in_capacity": "Capacidade (lugares)", "in_attendance": "Público presente", "in_opened": "Ano de inauguração", "in_pitch_length": "Comprimento do gramado (m)", "in_pitch_width": "Largura do gramado (m)", "out_occupancy_pct": "Ocupação", "out_empty_seats": "Lugares vazios", "out_age_years": "Idade em 2026", "out_pitch_area": "Área do gramado", "out_capacity_k": "Capacidade (milhares)", "chip0": "Maracanã · Rio", "chip1": "Wembley · Londres", "chip2": "Camp Nou · Barcelona", "chip3": "Azteca · Cidade do México", "chip4": "Lusail · Lusail"}, "es": {"title": "Stadium and Arena Atlas", "subtitle": "Compara estadios y arenas famosos por capacidad, ocupación, edad y superficie del campo.", "hero": "El cuenco del estadio, desde arriba", "note": "Las capacidades cambian según la configuración y la seguridad; las cifras de la demo son aproximadas y están marcadas así. Consulta el recinto para cifras oficiales.", "footer": "ARA 1787 · 127.0.0.1:17870 · solo local, ningún dato sale de esta máquina", "calculate": "Calcular", "result": "Resultado", "demo": "Cargar demo", "highlights": "Destacados", "error": "Revisa los valores e inténtalo de nuevo.", "in_capacity": "Capacidad (asientos)", "in_attendance": "Asistencia", "in_opened": "Año de inauguración", "in_pitch_length": "Largo del campo (m)", "in_pitch_width": "Ancho del campo (m)", "out_occupancy_pct": "Ocupación", "out_empty_seats": "Asientos vacíos", "out_age_years": "Edad en 2026", "out_pitch_area": "Superficie del campo", "out_capacity_k": "Capacidad (miles)", "chip0": "Maracaná · Río", "chip1": "Wembley · Londres", "chip2": "Camp Nou · Barcelona", "chip3": "Azteca · Ciudad de México", "chip4": "Lusail · Lusail"}};
const FIELDS = ["capacity", "attendance", "opened", "pitch_length", "pitch_width"];
const OUTS = [{"k": "occupancy_pct", "suffix": "%"}, {"k": "empty_seats", "suffix": ""}, {"k": "age_years", "suffix": ""}, {"k": "pitch_area", "suffix": " m\u00b2"}, {"k": "capacity_k", "suffix": "k"}];
let lang = localStorage.getItem("ara1787-lang") || "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function render(d){ last = d;
  const html = OUTS.map(o => '<div class="metric"><b>' + d[o.k] + o.suffix + '</b><span>' + t("out_"+o.k) + '</span></div>').join("");
  document.getElementById("metrics").innerHTML = html;
  document.getElementById("rows").innerHTML = html;
}
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1787-lang", lang); applyLang();
});
async function loadDemo(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("demoBtn").onclick = loadDemo;
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/atlas", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  const d = await r.json();
  if (!r.ok) { alert(t("error")); return; }
  render(d);
};
applyLang(); loadDemo();
</script></body></html>
"####;
use crate::nucleo::{compute, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;
pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1787\",\"porta\":17870}".to_string() }
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/atlas") => match compute(parse_input(body)) {
            Ok(r) => (200, "application/json", report_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17870")?;
    println!("ARA 1787 Stadium and Arena Atlas at http://127.0.0.1:17870");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}

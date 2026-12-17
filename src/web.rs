//! Servidor local 127.0.0.1:10870, só std. handle() é puro e testável.
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::nucleo::{demo_bairros, parse_bairros, relatorio_json};

pub const PORTA: u16 = 10870;
pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1087 · Public Lighting Atlas</title>
<style>
:root{--acc:#38e1ff;--acc2:#7c5cff;--bg:#070b16;--txt:#eef2ff;--mut:#9aa7c7;--line:rgba(255,255,255,.12)}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--acc) 22%,transparent),transparent),radial-gradient(700px 420px at -10% 110%,color-mix(in srgb,var(--acc2) 16%,transparent),transparent),var(--bg);color:var(--txt);min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 20px 48px}
header.top{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:16px;align-items:center;flex-wrap:wrap}
.mark{width:58px;height:58px;border-radius:18px;background:linear-gradient(140deg,var(--acc),var(--acc2));display:grid;place-items:center;font-weight:900;color:#0a0f1e;font-size:19px;box-shadow:0 10px 30px -10px var(--acc)}
h1{margin:0;font-size:clamp(24px,4vw,38px);line-height:1.1}
.tag{color:var(--mut);margin:4px 0 0}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);border:1px solid var(--line);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:var(--mut);font-weight:800;padding:8px 16px;border-radius:999px;cursor:pointer}
.langs button.on{background:var(--acc);color:#0a0f1e}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:14px;margin:26px 0}
.kpi{background:rgba(255,255,255,.05);border:1px solid var(--line);border-radius:20px;padding:18px;backdrop-filter:blur(8px)}
.kpi b{display:block;font-size:clamp(26px,3.4vw,40px);line-height:1.05;background:linear-gradient(90deg,var(--acc),var(--acc2));-webkit-background-clip:text;background-clip:text;color:transparent}
.kpi span{color:var(--mut);font-size:13px}
.card{background:rgba(255,255,255,.045);border:1px solid var(--line);border-radius:24px;padding:22px;margin:16px 0;backdrop-filter:blur(8px)}
.card h2{margin:0 0 4px;font-size:22px}.sub{color:var(--mut);margin:0 0 18px}
.card h3{margin:0 0 14px}
.rows{display:flex;flex-direction:column;gap:8px}
.row{display:flex;justify-content:space-between;gap:14px;flex-wrap:wrap;border-bottom:1px dashed var(--line);padding-bottom:8px;color:var(--mut)}
.row b{color:var(--txt)}
.pill{border:1px solid var(--glow,var(--acc));color:var(--glow,var(--acc));border-radius:999px;padding:2px 12px;font-size:12px;font-weight:800}
.note{color:var(--mut);font-size:14px;line-height:1.55}
footer{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;color:var(--mut);font-size:13px;margin-top:22px}
.mapgrid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}.tile{text-align:left;background:linear-gradient(160deg,rgba(255,255,255,.07),rgba(255,255,255,.02));border:1px solid var(--line);border-radius:20px;padding:18px;color:var(--txt);cursor:pointer;box-shadow:0 0 0 transparent;transition:.2s}.tile:hover,.tile.on{border-color:var(--glow);box-shadow:0 8px 32px -12px var(--glow)}.tile.span2{grid-column:span 2}@media(max-width:560px){.tile.span2{grid-column:span 1}}.tname{display:block;color:var(--mut);font-size:13px;letter-spacing:.08em;text-transform:uppercase}.tbig{display:block;font-size:44px;font-weight:800;color:var(--glow);line-height:1.1}.tsub{display:block;color:var(--mut);font-size:13px}.dots{display:flex;flex-wrap:wrap;gap:5px;margin-top:12px}.dots i{width:9px;height:9px;border-radius:50%;background:#2a3350}.dots i.lit{background:var(--glow);box-shadow:0 0 8px var(--glow)}
</style>
</head>
<body>
<div class="wrap">
<header class="top">
  <div class="brand"><div class="mark">1087</div>
    <div><h1 data-i18n="name">Public Lighting Atlas</h1><p class="tag" data-i18n="tagline"></p></div></div>
  <nav class="langs" aria-label="Language">
    <button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
  </nav>
</header>
<section class="kpis">
  <div class="kpi"><b id="k1v">–</b><span data-i18n="k1"></span></div>
  <div class="kpi"><b id="k2v">–</b><span data-i18n="k2"></span></div>
  <div class="kpi"><b id="k3v">–</b><span data-i18n="k3"></span></div>
  <div class="kpi"><b id="k4v">–</b><span data-i18n="k4"></span></div>
</section>
<section class="card"><h2 data-i18n="hero"></h2><p class="sub" data-i18n="heroSub"></p><div id="hero"></div></section>
<section class="card" id="detail"></section>
<section class="card"><p class="note" data-i18n="note"></p></section>
<footer><span data-i18n="local"></span><span data-i18n="demoData"></span><span>ARA 1087 · 127.0.0.1:10870</span></footer>
</div>
<script>
var I18N = {
 "en": {
  "name": "Public Lighting Atlas",
  "tagline": "Every pole on the map, every dark spot in sight.",
  "hero": "Pole map by neighborhood",
  "heroSub": "Tile size follows pole count; glow follows coverage. Click a tile for detail.",
  "k1": "Poles mapped",
  "k2": "Working coverage",
  "k3": "Dark spots",
  "k4": "Neighborhoods",
  "a": "poles",
  "b": "working",
  "c": "dark spots",
  "d": "poles/km",
  "e": "coverage",
  "f": "streets (km)",
  "good": "Good",
  "watch": "Watch",
  "critical": "Critical",
  "detail": "Neighborhood detail",
  "note": "Demo data is fictional and fixed. Coverage here means poles reported working — it does not replace the utility's or city hall's official records.",
  "local": "Local & private · 127.0.0.1 only · no telemetry",
  "demoData": "Deterministic offline demo"
 },
 "pt": {
  "name": "Atlas de Iluminação Pública",
  "tagline": "Cada poste no mapa, cada ponto escuro à vista.",
  "hero": "Mapa de postes por bairro",
  "heroSub": "O tamanho do bloco segue o nº de postes; o brilho, a cobertura. Clique para detalhar.",
  "k1": "Postes mapeados",
  "k2": "Cobertura funcionando",
  "k3": "Pontos escuros",
  "k4": "Bairros",
  "a": "postes",
  "b": "funcionando",
  "c": "pontos escuros",
  "d": "postes/km",
  "e": "cobertura",
  "f": "vias (km)",
  "good": "Bom",
  "watch": "Atenção",
  "critical": "Crítico",
  "detail": "Detalhe do bairro",
  "note": "Dados da demo são fictícios e fixos. Cobertura aqui é poste dado como funcionando — não substitui o registro oficial da concessionária ou da prefeitura.",
  "local": "Local e privado · só 127.0.0.1 · sem telemetria",
  "demoData": "Demo offline determinística"
 },
 "es": {
  "name": "Atlas de Alumbrado Público",
  "tagline": "Cada poste en el mapa, cada punto oscuro a la vista.",
  "hero": "Mapa de postes por barrio",
  "heroSub": "El tamaño del bloque sigue el nº de postes; el brillo, la cobertura. Haz clic para ver el detalle.",
  "k1": "Postes mapeados",
  "k2": "Cobertura en funcionamiento",
  "k3": "Puntos oscuros",
  "k4": "Barrios",
  "a": "postes",
  "b": "en funcionamiento",
  "c": "puntos oscuros",
  "d": "postes/km",
  "e": "cobertura",
  "f": "vías (km)",
  "good": "Bueno",
  "watch": "Atención",
  "critical": "Crítico",
  "detail": "Detalle del barrio",
  "note": "Los datos de la demo son ficticios y fijos. Cobertura aquí es poste dado por funcionando — no reemplaza el registro oficial de la concesionaria ni del ayuntamiento.",
  "local": "Local y privado · solo 127.0.0.1 · sin telemetría",
  "demoData": "Demo sin conexión determinista"
 }
};
var DEMO = {"agent": "ara1087", "reference_date": "2026-12-17", "neighborhoods": [{"name": "Centro", "poles": 1240, "working": 1205, "dark_spots": 14, "km": 38.5, "coverage_pct": 97.18, "density_per_km": 32.21, "status": "good"}, {"name": "Jardim Aurora", "poles": 860, "working": 792, "dark_spots": 31, "km": 29.0, "coverage_pct": 92.09, "density_per_km": 29.66, "status": "watch"}, {"name": "Vila Esperança", "poles": 640, "working": 521, "dark_spots": 58, "km": 24.5, "coverage_pct": 81.41, "density_per_km": 26.12, "status": "critical"}, {"name": "Parque Industrial", "poles": 980, "working": 955, "dark_spots": 9, "km": 41.0, "coverage_pct": 97.45, "density_per_km": 23.9, "status": "good"}, {"name": "Alto da Serra", "poles": 430, "working": 388, "dark_spots": 22, "km": 19.5, "coverage_pct": 90.23, "density_per_km": 22.05, "status": "watch"}, {"name": "Ribeirão", "poles": 515, "working": 402, "dark_spots": 47, "km": 22.0, "coverage_pct": 78.06, "density_per_km": 23.41, "status": "critical"}], "summary": {"neighborhoods": 6, "poles": 4665, "working": 4263, "coverage_pct": 91.38, "dark_spots": 181, "darkest": "Vila Esperança"}};
var lang = localStorage.getItem('ara1087-lang') || 'en';
if (!I18N[lang]) lang = 'en';
function t(k){ return I18N[lang][k] || k; }
function row(label, value){ return '<div class="row"><span>'+label+'</span><b>'+value+'</b></div>'; }
function setKpis(v){ for (var i=0;i<4;i++) document.getElementById('k'+(i+1)+'v').textContent = v[i]; }

var sel = 0;
function renderHero(d){
  var maxP = Math.max.apply(null, d.neighborhoods.map(function(n){return n.poles;}));
  var html = '<div class="mapgrid">';
  d.neighborhoods.forEach(function(n, i){
    var cov = n.coverage_pct;
    var glow = cov >= 95 ? 'var(--acc)' : (cov >= 85 ? '#ffb35c' : '#ff6b6b');
    var span = n.poles > maxP*0.8 ? ' span2' : '';
    html += '<button class="tile'+span+(i===sel?' on':'')+'" data-i="'+i+'" style="--glow:'+glow+'">'
      + '<span class="tname">'+n.name+'</span>'
      + '<span class="tbig">'+cov.toFixed(1)+'%</span>'
      + '<span class="tsub">'+n.poles+' '+t('a')+' · '+n.dark_spots+' '+t('c')+'</span>'
      + '<span class="dots">'+dots(n)+'</span></button>';
  });
  html += '</div>';
  document.getElementById('hero').innerHTML = html;
  Array.prototype.forEach.call(document.querySelectorAll('.tile'), function(el){
    el.addEventListener('click', function(){ sel = +el.getAttribute('data-i'); renderAll(); });
  });
  var n = d.neighborhoods[sel];
  document.getElementById('detail').innerHTML =
    '<h3>'+t('detail')+': '+n.name+'</h3><div class="rows">'
    + row(t('a'), n.poles) + row(t('b'), n.working) + row(t('e'), n.coverage_pct.toFixed(1)+'%')
    + row(t('c'), n.dark_spots) + row(t('f'), n.km) + row(t('d'), n.density_per_km.toFixed(1))
    + row(t('good')+' / '+t('watch')+' / '+t('critical'), t(n.status)) + '</div>';
}
function dots(n){
  var out = '', total = 24, lit = Math.round(total * n.coverage_pct / 100);
  for (var i=0;i<total;i++) out += '<i class="'+(i<lit?'lit':'dark')+'"></i>';
  return out;
}

function renderAll(){
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.title = 'ARA 1087 · ' + t('name');
  Array.prototype.forEach.call(document.querySelectorAll('[data-i18n]'), function(el){
    el.textContent = t(el.getAttribute('data-i18n'));
  });
  Array.prototype.forEach.call(document.querySelectorAll('[data-lang]'), function(el){
    el.classList.toggle('on', el.getAttribute('data-lang') === lang);
  });
  setKpis([d.summary.poles, d.summary.coverage_pct.toFixed(1)+'%', d.summary.dark_spots, d.summary.neighborhoods]);
  renderHero(DEMO);
}
Array.prototype.forEach.call(document.querySelectorAll('[data-lang]'), function(el){
  el.addEventListener('click', function(){
    lang = el.getAttribute('data-lang');
    localStorage.setItem('ara1087-lang', lang);
    renderAll();
  });
});
renderAll();
fetch('/api/demo').then(function(r){ return r.json(); }).then(function(d){ DEMO = d; renderAll(); }).catch(function(){});
</script>
</body>
</html>
"##;

fn resposta(status: &str, tipo: &str, corpo: &str) -> String {
    format!("HTTP/1.1 {}\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            status, tipo, corpo.len(), corpo)
}

pub fn handle(req: &str) -> String {
    let mut partes = req.splitn(2, "\r\n\r\n");
    let cab = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cab.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => resposta("200 OK", "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => resposta("200 OK", "application/json",
            "{\"ok\":true,\"agente\":\"ara1087\",\"porta\":10870}"),
        ("GET", "/api/demo") => resposta("200 OK", "application/json", &relatorio_json(&demo_bairros())),
        ("POST", "/api/atlas") => match parse_bairros(corpo) {
            Ok(b) => resposta("200 OK", "application/json", &relatorio_json(&b)),
            Err(e) => resposta("400 Bad Request", "application/json",
                &format!("{{\"ok\":false,\"error\":\"{}\"}}", e.replace('"', "'"))),
        },
        _ => resposta("404 Not Found", "application/json", "{\"ok\":false,\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1087 · Public Lighting Atlas — http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 65536];
            if let Ok(n) = s.read(&mut buf) {
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                let _ = s.write_all(handle(&req).as_bytes());
            }
        }
    }
    Ok(())
}

// Trilingual page (EN default, PT/ES selector, localStorage) + tiny HTTP server.
use std::io::{Read, Write};
use std::net::TcpListener;

use crate::json::{get_number, get_string};
use crate::nucleo::{demo_input, output_json, plan, Input};

pub const DEFAULT_PORT: u16 = 19630;

pub fn pagina_html() -> &'static str {
    PAGINA
}

pub fn health_json(port: u16) -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1963\",\"porta\":{}}}", port)
}

fn input_from_json(body: &str) -> Input {
    Input {
        base: get_string(body, "base").unwrap_or_default(),
        servings: get_number(body, "servings").unwrap_or(0.0),
        heat: get_number(body, "heat").unwrap_or(0.0),
        tempering: get_string(body, "tempering").unwrap_or_default(),
    }
}

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "200 OK", 400 => "400 Bad Request", _ => "404 Not Found" };
    let msg = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body
    );
    let _ = stream.write_all(msg.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1963 http://127.0.0.1:{}", actual);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
            respond(&mut stream, 200, "text/html; charset=utf-8", PAGINA);
        } else if first.starts_with("GET /api/health") {
            respond(&mut stream, 200, "application/json", &health_json(actual));
        } else if first.starts_with("GET /api/demo") {
            let out = plan(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json", &output_json(&out));
        } else if first.starts_with("POST /api/curry") {
            match plan(&input_from_json(&body)) {
                Ok(out) => respond(&mut stream, 200, "application/json", &output_json(&out)),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else {
            respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}");
        }
    }
    Ok(())
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Indian Curry Spice Notebook · ara1963</title>
<style>
:root{--acc:#f472b6;--acc2:#fbbf24}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f472b633,transparent),radial-gradient(700px 420px at 0% 110%,#fbbf2426,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(25px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:var(--acc)}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--acc);color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008}
.hero svg{max-width:100%;height:auto}.hero p{color:var(--acc);font-weight:700;margin:8px 0 0;font-size:17px}
.form{display:grid;gap:14px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:var(--acc);color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:var(--acc);border:1.5px solid var(--acc);border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#f472b614;border:1px solid #f472b655;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:26px;color:var(--acc);word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}.hero{background:linear-gradient(120deg,#2a1430,#141d2d 60%);text-align:left;display:flex;flex-wrap:wrap;gap:18px;align-items:center}.form{grid-template-columns:repeat(auto-fit,minmax(160px,1fr))}.stat{border-top:4px solid var(--acc)}
</style></head><body>
<header><div><h1><span class="num">ara1963</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 340 240" width="340" height="240" role="img" aria-label="spice tempering pan"><circle cx="150" cy="122" r="88" fill="#1c1020" stroke="#f472b6" stroke-width="5"/><circle cx="150" cy="122" r="64" fill="#2a1430" stroke="#fbbf24" stroke-width="2" opacity="0.9"/><rect x="232" y="112" width="92" height="18" rx="9" fill="#f472b6"/><g fill="#fbbf24"><circle cx="118" cy="98" r="6"/><circle cx="150" cy="86" r="6"/><circle cx="182" cy="100" r="6"/><circle cx="128" cy="132" r="6"/><circle cx="168" cy="140" r="6"/><circle cx="150" cy="116" r="7"/></g><g fill="#ef4444"><path d="M104 148 q14-4 20 8 q-14 4-20-8"/><path d="M176 74 q14-4 20 8 q-14 4-20-8"/></g><g stroke="#f472b6" stroke-width="4" fill="none" stroke-linecap="round" opacity="0.8"><path d="M116 52 q6-12 0-22"/><path d="M150 46 q6-12 0-22"/><path d="M184 52 q6-12 0-22"/></g><circle cx="292" cy="62" r="24" fill="none" stroke="#fbbf24" stroke-width="4"/><circle cx="292" cy="62" r="9" fill="#fbbf24"/></svg><div><p id="t-hero"></p><div class="note" id="t-note"></div></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Indian Curry Spice Notebook", "subtitle": "Curry bases, tempering and regional dishes", "hero": "A tempering pan sizzling with seeds and chilies", "run": "Temper the curry", "demo": "Load demo", "result": "Curry notebook", "note": "Regional recipes vary by home; adjust salt, heat and sourness to taste.", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_base": "Curry base", "f_servings": "Servings", "f_heat": "Heat 0–5", "f_tempering": "Tempering (tadka)", "opt_tomato_onion": "Tomato-onion", "opt_coconut": "Coconut", "opt_yogurt": "Yogurt", "opt_spinach": "Spinach", "opt_dal": "Dal", "opt_mustard_seed": "Mustard seed", "opt_cumin_seed": "Cumin seed", "opt_curry_leaf": "Curry leaf", "opt_panch_phoron": "Panch phoron", "r_base": "Base", "r_servings": "Servings", "r_onion_g": "Onion (g)", "r_tomato_g": "Tomato (g)", "r_ginger_g": "Ginger (g)", "r_garlic_g": "Garlic (g)", "r_turmeric_g": "Turmeric (g)", "r_cumin_g": "Cumin (g)", "r_coriander_g": "Coriander (g)", "r_garam_g": "Garam masala (g)", "r_chili_g": "Chili (g)", "r_tempering_g": "Tempering seeds (g)", "r_liquid_ml": "Liquid (ml)", "r_cook_min": "Cooking (min)", "r_warnings": "Technique notes", "w_bloom_spices": "Bloom ground spices briefly in fat; do not let them scorch.", "w_yogurt_curdle": "Whisk yogurt smooth and add off the boil to avoid curdling.", "w_spinach_color": "Add spinach late and keep it bright green.", "w_dal_foam": "Skim dal foam and finish with the tempering poured over.", "w_very_hot": "High heat level: fresh chilies vary, add in stages.", "w_tempering_hot": "Heat the fat until seeds sizzle at once, then pour over."}, "pt": {"title": "Indian Curry Spice Notebook", "subtitle": "Bases de curry, tempero tadka e pratos regionais", "hero": "Uma frigideira de tempero chiando com sementes e pimentas", "run": "Temperar o curry", "demo": "Carregar demo", "result": "Caderno do curry", "note": "Receitas regionais variam por casa; ajuste sal, picante e acidez ao paladar.", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_base": "Base do curry", "f_servings": "Porções", "f_heat": "Picante 0–5", "f_tempering": "Tempero (tadka)", "opt_tomato_onion": "Tomate-cebola", "opt_coconut": "Coco", "opt_yogurt": "Iogurte", "opt_spinach": "Espinafre", "opt_dal": "Dal", "opt_mustard_seed": "Semente de mostarda", "opt_cumin_seed": "Semente de cominho", "opt_curry_leaf": "Folha de curry", "opt_panch_phoron": "Panch phoron", "r_base": "Base", "r_servings": "Porções", "r_onion_g": "Cebola (g)", "r_tomato_g": "Tomate (g)", "r_ginger_g": "Gengibre (g)", "r_garlic_g": "Alho (g)", "r_turmeric_g": "Cúrcuma (g)", "r_cumin_g": "Cominho (g)", "r_coriander_g": "Coentro (g)", "r_garam_g": "Garam masala (g)", "r_chili_g": "Pimenta (g)", "r_tempering_g": "Sementes do tempero (g)", "r_liquid_ml": "Líquido (ml)", "r_cook_min": "Preparo (min)", "r_warnings": "Notas de técnica", "w_bloom_spices": "Desperte as especiarias moídas brevemente na gordura; não deixe queimar.", "w_yogurt_curdle": "Bata o iogurte até liso e adicione fora da fervura para não talhar.", "w_spinach_color": "Adicione o espinafre no fim e mantenha o verde vivo.", "w_dal_foam": "Retire a espuma do dal e finalize com o tempero por cima.", "w_very_hot": "Picante alto: pimentas frescas variam, adicione em etapas.", "w_tempering_hot": "Aqueça a gordura até as sementes chiarem na hora e despeje por cima."}, "es": {"title": "Indian Curry Spice Notebook", "subtitle": "Bases de curry, templado tadka y platos regionales", "hero": "Una sartén de templado chisporroteando con semillas y chiles", "run": "Templar el curry", "demo": "Cargar demo", "result": "Cuaderno del curry", "note": "Las recetas regionales varían por hogar; ajusta sal, picante y acidez al gusto.", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_base": "Base del curry", "f_servings": "Porciones", "f_heat": "Picante 0–5", "f_tempering": "Templado (tadka)", "opt_tomato_onion": "Tomate-cebolla", "opt_coconut": "Coco", "opt_yogurt": "Yogur", "opt_spinach": "Espinaca", "opt_dal": "Dal", "opt_mustard_seed": "Semilla de mostaza", "opt_cumin_seed": "Semilla de comino", "opt_curry_leaf": "Hoja de curry", "opt_panch_phoron": "Panch phoron", "r_base": "Base", "r_servings": "Porciones", "r_onion_g": "Cebolla (g)", "r_tomato_g": "Tomate (g)", "r_ginger_g": "Jengibre (g)", "r_garlic_g": "Ajo (g)", "r_turmeric_g": "Cúrcuma (g)", "r_cumin_g": "Comino (g)", "r_coriander_g": "Cilantro (g)", "r_garam_g": "Garam masala (g)", "r_chili_g": "Chile (g)", "r_tempering_g": "Semillas del templado (g)", "r_liquid_ml": "Líquido (ml)", "r_cook_min": "Preparación (min)", "r_warnings": "Notas de técnica", "w_bloom_spices": "Despierta las especias molidas brevemente en la grasa; no dejes que se quemen.", "w_yogurt_curdle": "Bate el yogur hasta liso y añádelo fuera del hervor para que no se corte.", "w_spinach_color": "Añade la espinaca al final y mantén el verde vivo.", "w_dal_foam": "Retira la espuma del dal y termina con el templado por encima.", "w_very_hot": "Picante alto: los chiles frescos varían, añade por etapas.", "w_tempering_hot": "Calienta la grasa hasta que las semillas chisporroteen al instante y vierte por encima."}};
var FIELDS=[{"id": "base", "type": "select", "options": ["tomato_onion", "coconut", "yogurt", "spinach", "dal"], "default": "tomato_onion"}, {"id": "servings", "type": "number", "options": null, "default": 4}, {"id": "heat", "type": "number", "options": null, "default": 3}, {"id": "tempering", "type": "select", "options": ["mustard_seed", "cumin_seed", "curry_leaf", "panch_phoron"], "default": "cumin_seed"}];
var lang=localStorage.getItem("ara1963-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/curry",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1963-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

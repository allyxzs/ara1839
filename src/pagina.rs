pub const PAGE:&str=r###"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1839 — Digital Nomad Base Planner</title><style>
:root{--acc:#38bdf8;--acc2:#818cf8}*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 15% -10%,#38bdf833,transparent),radial-gradient(800px 480px at 95% 0%,#818cf82e,transparent),#070b14;color:#e8eef7}
.wrap{max-width:1180px;margin:auto;padding:26px 18px 44px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:7px 14px;font-size:13px}.langs button{background:transparent;color:#cbd5e1;border:1px solid #ffffff33;border-radius:999px;padding:7px 14px;cursor:pointer;font-weight:700}.langs button.on{background:var(--acc);color:#081018;border-color:var(--acc)}
h1{font-size:clamp(30px,5vw,52px);margin:20px 0 8px;line-height:1.05}h1 em{color:var(--acc);font-style:normal}.sub{color:#aebacd;max-width:760px;font-size:17px}
.grid{display:grid;grid-template-columns:1.15fr .85fr;gap:18px;margin-top:22px}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:24px;padding:20px;backdrop-filter:blur(10px);box-shadow:0 18px 44px #0008}
.card h2{margin:0 0 14px;font-size:17px;color:var(--acc)}textarea{width:100%;min-height:210px;background:#05090f;color:#dbeafe;border:1px solid #ffffff26;border-radius:16px;padding:13px;font-family:ui-monospace,monospace;font-size:13px}
.btns{display:flex;flex-wrap:wrap;gap:10px;margin-top:12px}button.act{border:0;border-radius:999px;padding:11px 20px;font-weight:800;cursor:pointer;background:linear-gradient(90deg,var(--acc),var(--acc2));color:#081018}button.ghost{background:#ffffff14;color:#e8eef7;border:1px solid #ffffff2a}
pre{white-space:pre-wrap;word-break:break-word;background:#05090f;border-radius:16px;padding:14px;font-size:13px;max-height:340px;overflow:auto}
.kpis{display:flex;flex-wrap:wrap;gap:10px}.kpi{flex:1 1 130px;background:#ffffff0d;border:1px solid #ffffff1c;border-radius:18px;padding:13px}.kpi b{display:block;font-size:23px;color:var(--acc)}.kpi span{font-size:12px;color:#9fb0c3}
.note{color:#fbbf24;font-size:13.5px}footer{color:#7d8da3;font-size:13px;margin-top:24px}
.cafe{position:relative;min-height:250px}.mapgrid{position:absolute;inset:0;background:repeating-linear-gradient(0deg,transparent 0 34px,#ffffff14 34px 35px),repeating-linear-gradient(90deg,transparent 0 34px,#ffffff14 34px 35px);border-radius:20px}.pin{position:absolute;transform:translate(-50%,-50%);background:var(--acc);color:#04121f;border:0;border-radius:999px;padding:6px 12px;font-weight:700;cursor:pointer;box-shadow:0 0 22px var(--acc)}.laptop{position:absolute;left:50%;bottom:14px;transform:translateX(-50%);width:min(300px,80%)}.screen{background:#0b1626;border:2px solid var(--acc);border-radius:14px 14px 0 0;padding:16px;text-align:center;color:var(--acc);font-weight:700}.kb{height:12px;background:#1e293b;border-radius:0 0 14px 14px}
</style></head><body><div class="wrap">
<header><span class="pill">ARA 1839 · <span data-i="local"></span>:18390</span>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button> <button data-lang="pt">PT</button> <button data-lang="es">ES</button></nav></header>
<h1><em>ARA 1839</em> · <span data-i="title"></span></h1><p class="sub" data-i="sub"></p>
<div class="grid"><section class="card"><h2 data-i="hero"></h2><div class="hero cafe"><div class="mapgrid"></div><button class="pin" style="left:12%;top:30%" data-pin="Lisbon">Lisbon</button><button class="pin" style="left:38%;top:62%" data-pin="Chiang Mai">Chiang Mai</button><button class="pin" style="left:64%;top:24%" data-pin="Mexico City">Mexico City</button><button class="pin" style="left:84%;top:58%" data-pin="Tbilisi">Tbilisi</button><div class="laptop"><div class="screen">☕ ▦▦▦<br><span id="pinLabel">Lisbon · 180 Mbps</span></div><div class="kb"></div></div></div><p class="note" data-i="note"></p></section>
<section class="card"><h2 data-i="input"></h2><textarea id="inp">{
 "bases": [
  {
   "name": "Lisbon",
   "rent": 950,
   "cowork": 140,
   "food": 520,
   "transport": 45,
   "internet_mbps": 180,
   "visa_days": 90,
   "planned_days": 75
  },
  {
   "name": "Chiang Mai",
   "rent": 420,
   "cowork": 90,
   "food": 310,
   "transport": 60,
   "internet_mbps": 220,
   "visa_days": 60,
   "planned_days": 58
  },
  {
   "name": "Mexico City",
   "rent": 780,
   "cowork": 120,
   "food": 430,
   "transport": 35,
   "internet_mbps": 120,
   "visa_days": 180,
   "planned_days": 120
  },
  {
   "name": "Tbilisi",
   "rent": 560,
   "cowork": 80,
   "food": 360,
   "transport": 25,
   "internet_mbps": 90,
   "visa_days": 365,
   "planned_days": 200
  }
 ]
}</textarea>
<div class="btns"><button class="act" id="go" data-i="analyze"></button><button class="act ghost" id="demob" data-i="demo"></button></div>
<h2 style="margin-top:18px" data-i="summary"></h2><div class="kpis" id="kpis"></div>
<h2 style="margin-top:18px" data-i="result"></h2><pre id="out">—</pre></section></div>
<footer data-i="footer"></footer></div>
<script>
const I18N={"en": {"title": "Digital Nomad Base Planner", "sub": "Monthly base cost, workspace quality and visa-stay margin per city — before you book the flight.", "hero": "Laptop café map — tap a pin", "note": "Visa rules change often and depend on nationality: confirm stay limits with official sources. Costs are your own estimates.", "demo": "Run demo", "analyze": "Analyze", "input": "Input (JSON)", "result": "Result", "local": "Local only · 127.0.0.1", "lang": "Language", "health": "Health", "summary": "Summary", "items": "Breakdown", "loading": "Loading…", "error": "Could not analyze: check the JSON.", "footer": "ARA local-first agent · no cloud, no telemetry, zero dependencies."}, "pt": {"title": "Planejador de Base Nômade Digital", "sub": "Custo mensal da base, qualidade do workspace e margem de permanência do visto por cidade — antes de reservar o voo.", "hero": "Mapa de cafés com laptop — toque num pino", "note": "Regras de visto mudam e dependem da nacionalidade: confirme limites de permanência em fontes oficiais. Custos são suas estimativas.", "demo": "Rodar demo", "analyze": "Analisar", "input": "Entrada (JSON)", "result": "Resultado", "local": "Só local · 127.0.0.1", "lang": "Idioma", "health": "Saúde", "summary": "Resumo", "items": "Detalhes", "loading": "Carregando…", "error": "Não deu para analisar: confira o JSON.", "footer": "Agente ARA local-first · sem nuvem, sem telemetria, zero dependências."}, "es": {"title": "Planificador de Base Nómada Digital", "sub": "Costo mensual de la base, calidad del espacio de trabajo y margen de estadía de la visa por ciudad — antes de reservar el vuelo.", "hero": "Mapa de cafés con laptop — toca un pin", "note": "Las reglas de visa cambian y dependen de la nacionalidad: confirma los límites en fuentes oficiales. Los costos son tus estimaciones.", "demo": "Ejecutar demo", "analyze": "Analizar", "input": "Entrada (JSON)", "result": "Resultado", "local": "Solo local · 127.0.0.1", "lang": "Idioma", "health": "Salud", "summary": "Resumen", "items": "Detalle", "loading": "Cargando…", "error": "No se pudo analizar: revisa el JSON.", "footer": "Agente ARA local-first · sin nube, sin telemetría, cero dependencias."}};
let lang=localStorage.getItem('ara1839-lang')||'en'; if(!I18N[lang])lang='en';
function apply(l){lang=l;localStorage.setItem('ara1839-lang',l);document.documentElement.lang=l==='pt'?'pt-BR':l;
document.querySelectorAll('[data-i]').forEach(e=>e.textContent=I18N[l][e.dataset.i]);
document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===l));}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>apply(b.dataset.lang));
const out=document.getElementById('out'),kpis=document.getElementById('kpis');
function show(r){out.textContent=JSON.stringify(r,null,1);
kpis.innerHTML=Object.entries(r.summary||{}).map(([k,v])=>'<div class="kpi"><b>'+v+'</b><span>'+k+'</span></div>').join('');}
async function post(){out.textContent=I18N[lang].loading;try{const r=await fetch('/api/plan',{method:'POST',headers:{'Content-Type':'application/json'},body:document.getElementById('inp').value});
const j=await r.json(); if(!r.ok)throw new Error(j.error||r.status); show(j);}catch(e){out.textContent=I18N[lang].error+' '+e.message;}}
document.getElementById('go').onclick=post;
document.getElementById('demob').onclick=async()=>{const r=await fetch('/api/demo');show(await r.json());};
document.querySelectorAll('.pin').forEach(p=>p.onclick=()=>{const el=document.getElementById('pinLabel');if(el)el.textContent=p.dataset.pin;});
const fc=document.getElementById('fareCard'); if(fc)fc.onclick=()=>{document.getElementById('tapMsg').textContent='✓ OK';post();};
apply(lang); post();
</script></body></html>"###;

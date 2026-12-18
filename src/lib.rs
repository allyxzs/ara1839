
pub mod json; pub mod pagina;
use json::Json;
#[derive(Debug,Clone)] pub struct Item{pub name:String,pub value:f64,pub detail:String}
#[derive(Debug,Clone)] pub struct Analysis{pub summary:Vec<(String,String)>,pub items:Vec<Item>,pub headline:String}
pub fn fmt2(v:f64)->String{format!("{v:.2}")}
pub fn result_json(a:&Analysis)->String{
 let sum=a.summary.iter().map(|(k,v)|format!("\"{}\":\"{}\"",json::esc(k),json::esc(v))).collect::<Vec<_>>().join(",");
 let items=a.items.iter().map(|i|format!("{{\"name\":\"{}\",\"value\":{},\"detail\":\"{}\"}}",json::esc(&i.name),fmt2(i.value),json::esc(&i.detail))).collect::<Vec<_>>().join(",");
 format!("{{\"agent\":\"ara1839\",\"summary\":{{{sum}}},\"items\":[{items}]}}")}
pub fn chart_svg(a:&Analysis)->String{
 let mx=a.items.iter().map(|i|i.value).fold(1.0f64,f64::max);let w=760;let bh=34;let h=70+a.items.len()*(bh+12);
 let mut rows=String::new();
 for (i,it) in a.items.iter().enumerate(){let y=56+i*(bh+12);let bw=(4.0f64).max((w as f64-300.0)*it.value/mx);
  rows.push_str(&format!("<text x=\"24\" y=\"{}\" fill=\"#dbeafe\" font-size=\"15\">{}</text><rect x=\"230\" y=\"{y}\" width=\"{bw:.1}\" height=\"{bh}\" rx=\"9\" fill=\"#38bdf8\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#e8eef7\" font-size=\"15\">{:.2}</text>\n",y+22,xml(&it.name),238.0+bw,y+22,it.value));}
 format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"#070b14\"/><text x=\"24\" y=\"34\" fill=\"#38bdf8\" font-size=\"20\" font-weight=\"bold\">Monthly base cost (demo)</text>\n{rows}</svg>\n")}
pub fn xml(s:&str)->String{s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")}
pub fn demo_analysis()->Analysis{analyze(&json::parse(DEMO_JSON).expect("demo json")).expect("demo analysis")}
pub fn demo_text()->String{let a=demo_analysis();let mut o=format!("ARA 1839 — Digital Nomad Base Planner (demo, 2026-12-18)\n");
 for i in &a.items{o.push_str(&format!("- {:<22} {}\n",i.name,i.detail));}o.push_str(&a.headline);o.push('\n');o}

pub const DEMO_JSON:&str=r#"{"bases": [{"name": "Lisbon", "rent": 950, "cowork": 140, "food": 520, "transport": 45, "internet_mbps": 180, "visa_days": 90, "planned_days": 75}, {"name": "Chiang Mai", "rent": 420, "cowork": 90, "food": 310, "transport": 60, "internet_mbps": 220, "visa_days": 60, "planned_days": 58}, {"name": "Mexico City", "rent": 780, "cowork": 120, "food": 430, "transport": 35, "internet_mbps": 120, "visa_days": 180, "planned_days": 120}, {"name": "Tbilisi", "rent": 560, "cowork": 80, "food": 360, "transport": 25, "internet_mbps": 90, "visa_days": 365, "planned_days": 200}]}"#;
pub fn analyze(input:&Json)->Result<Analysis,String>{
 let bases=input.get("bases").and_then(|v|v.arr()).ok_or("expected {\"bases\":[...]}")?;
 if bases.is_empty(){return Err("bases must not be empty".into())}
 let mut items=Vec::new();let mut total=0.0;let mut overstays=0;let mut cheapest=(String::new(),f64::MAX);let mut best_ws=(String::new(),-1.0f64);
 for b in bases{
  let name=b.req_str("name")?;let rent=b.req_num("rent")?;let cowork=b.req_num("cowork")?;let food=b.req_num("food")?;
  let transport=b.req_num("transport")?;let internet=b.req_num("internet_mbps")?;let visa=b.req_num("visa_days")?;let planned=b.req_num("planned_days")?;
  if [rent,cowork,food,transport,internet,planned].iter().any(|v|*v<0.0){return Err(format!("{name}: values must be >= 0"))}
  if visa<=0.0{return Err(format!("{name}: visa_days must be > 0"))}
  let monthly=rent+cowork+food+transport;total+=monthly;
  let margin=visa-planned;if margin<0.0{overstays+=1}
  let ws=((internet.min(100.0))*0.7+if cowork>0.0{30.0}else{10.0}).min(100.0);
  if monthly<cheapest.1{cheapest=(name.clone(),monthly)}if ws>best_ws.1{best_ws=(name.clone(),ws)}
  let verdict=if margin<0.0{"OVERSTAY"}else if margin<15.0{"tight"}else{"ok"};
  items.push(Item{name:name.clone(),value:monthly,detail:format!("{monthly:.2}/month · {}/day · workspace {ws:.0}/100 · visa margin {margin:.0}d [{verdict}]",fmt2(monthly/30.0))});
 }
 let avg=total/items.len() as f64;
 Ok(Analysis{summary:vec![("cheapest".into(),format!("{} ({})",cheapest.0,fmt2(cheapest.1))),("avg_monthly".into(),fmt2(avg)),("overstays".into(),overstays.to_string()),("best_workspace".into(),format!("{} ({:.0}/100)",best_ws.0,best_ws.1))],
  headline:format!("cheapest {} {} · avg {}/month · {} overstay(s) · best workspace {}",cheapest.0,fmt2(cheapest.1),fmt2(avg),overstays,best_ws.0),items})}

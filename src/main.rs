
use std::io::{Read,Write};use std::net::TcpListener;
fn main(){let args:Vec<String>=std::env::args().skip(1).collect();
 let cmd=args.first().map(|s|s.as_str()).unwrap_or("demo");
 match cmd{
  "--version"|"version"=>println!("ara1839 1.0.0"),
  "demo"=>print!("{}",ara1839::demo_text()),
  "plan"=>{let path=args.get(1).unwrap_or_else(||{eprintln!("usage: ara1839 plan <file.json>");std::process::exit(2)});
    let src=std::fs::read_to_string(path).unwrap_or_else(|e|{eprintln!("{e}");std::process::exit(1)});
    match ara1839::json::parse(&src).and_then(|j|ara1839::analyze(&j)){Ok(a)=>{for i in &a.items{println!("- {:<22} {}",i.name,i.detail)}println!("{}",a.headline)}
    Err(e)=>{eprintln!("error: {e}");std::process::exit(1)}}}
  "grafico"=>{let svg=ara1839::chart_svg(&ara1839::demo_analysis());
    if let Some(p)=args.get(1){std::fs::write(p,svg).expect("write grafico")}else{print!("{svg}")}}
  "serve"=>serve(),
  _=>{eprintln!("usage: ara1839 [demo|plan <file.json>|grafico [path]|serve|--version]");std::process::exit(2)}}}
fn respond(s:&mut std::net::TcpStream,code:u16,ctype:&str,body:&str){
 let status=match code{200=>"200 OK",400=>"400 Bad Request",404=>"404 Not Found",_=>"500 Error"};
 let _=write!(s,"HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len());}
fn serve(){let addr="127.0.0.1:18390";let listener=TcpListener::bind(addr).expect("bind");
 println!("ARA 1839 at http://{addr} (Ctrl+C to stop)");
 for stream in listener.incoming(){if let Ok(mut s)=stream{handle(&mut s)}}}
fn handle(s:&mut std::net::TcpStream){
 let mut buf=[0u8;65536];let n=s.read(&mut buf).unwrap_or(0);let req=String::from_utf8_lossy(&buf[..n]).to_string();
 let mut parts=req.splitn(2,"\r\n\r\n");let head=parts.next().unwrap_or("");let body=parts.next().unwrap_or("");
 let line=head.lines().next().unwrap_or("");let mut it=line.split_whitespace();
 let method=it.next().unwrap_or("");let path=it.next().unwrap_or("/");
 match (method,path){
  ("GET","/")=>respond(s,200,"text/html; charset=utf-8",ara1839::pagina::PAGE),
  ("GET","/api/health")=>respond(s,200,"application/json","{\"ok\":true,\"agente\":\"ara1839\",\"porta\":18390}"),
  ("GET","/api/demo")=>respond(s,200,"application/json",&ara1839::result_json(&ara1839::demo_analysis())),
  ("POST","/api/plan")=>match ara1839::json::parse(body).and_then(|j|ara1839::analyze(&j)){
    Ok(a)=>respond(s,200,"application/json",&ara1839::result_json(&a)),
    Err(e)=>respond(s,400,"application/json",&format!("{{\"error\":\"{}\"}}",ara1839::json::esc(&e)))},
  _=>respond(s,404,"application/json","{\"error\":\"not found\"}")}}

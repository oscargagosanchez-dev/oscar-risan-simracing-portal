use std::{io::{self, Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, sync::{Arc, Mutex}, thread, time::{Duration, Instant}};
use serde_json::{json, Value};
use risan_lmu_data_bridge_core::LmuDataBridgeCore;

const PORT:u16=8797;
const PAGE:&str=include_str!("viewer.html");
struct State { active:bool, snapshot:Value, updated:Instant, events:Vec<Value>, seq:u64 }
fn prompt(s:&str)->String {print!("{}",s);io::stdout().flush().unwrap();let mut v=String::new();io::stdin().read_line(&mut v).unwrap();v.trim().to_string()}
fn respond(s:&mut TcpStream,status:&str,ctype:&str,body:&str){
 let _=write!(s,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'\r\n\r\n{}",status,ctype,body.len(),body);
}
fn serve(mut s:TcpStream, state:&Arc<Mutex<State>>,code:&str){
 let _=s.set_read_timeout(Some(Duration::from_millis(750)));let _=s.set_write_timeout(Some(Duration::from_millis(750)));
 let mut req=Vec::new();let mut buf=[0u8;1024];
 let started=Instant::now();
 while req.len()<8192 && started.elapsed()<Duration::from_secs(2) {match s.read(&mut buf){Ok(0)|Err(_)=>return,Ok(n)=>{req.extend_from_slice(&buf[..n]);if req.windows(4).any(|x|x==b"\r\n\r\n"){break}}}}
 let Ok(req)=std::str::from_utf8(&req) else{return};
 if !req.contains("\r\n\r\n"){return}
 let first=req.lines().next().unwrap_or("");
 let mut parts=first.split_whitespace();
 if parts.next()!=Some("GET"){respond(&mut s,"405 Method Not Allowed","text/plain","Solo lectura");return}
 match parts.next(){
 Some("/")=>respond(&mut s,"200 OK","text/html; charset=utf-8",PAGE),
 Some("/api/status")=>{
 let authorized=req.lines().skip(1).take_while(|l|!l.is_empty()).any(|l|l.split_once(':').map(|(k,v)|k.eq_ignore_ascii_case("authorization")&&v.trim()==format!("Bearer {}",code)).unwrap_or(false));
 if !authorized{respond(&mut s,"401 Unauthorized","application/json","{}");return}
 let body={let st=state.lock().unwrap();let age=st.updated.elapsed().as_millis() as u64;json!({"protocol":"risan-lan-test/0.2","active":st.active&&age<1500,"sample_age_ms":age,"snapshot":st.snapshot,"events":st.events,"sequence":st.seq}).to_string()};
 respond(&mut s,"200 OK","application/json",&body)
 },_=>respond(&mut s,"404 Not Found","text/plain","No encontrado")
 }
}
fn main(){
 println!("RISAN AUTOCLIPS LAN TEST v0.3 | solo diagnostico, no crea clips");
 let (ip,code)=match load_config("gaming"){
 Some(c)=>{println!("Configuracion recuperada. Para cambiarla, usa --config.");c},
 None=>{
 let ip:Ipv4Addr=match prompt("IP LAN de ESTE PC gaming: ").parse(){Ok(i)=>i,Err(_)=>{let _=prompt("IP invalida. Enter para cerrar");return}};
 let code=prompt("Codigo de conexion LAN (8-64 letras/numeros): ");
 if !valid_config(ip,&code){let _=prompt("IP privada o codigo invalido. Enter para cerrar");return}
 (ip,code)
 }};
 let listener=match TcpListener::bind((ip,PORT)){Ok(l)=>l,Err(e)=>{eprintln!("No se pudo abrir servidor LAN: {}",e);let _=prompt("Enter para cerrar");return}};
 if let Err(e)=save_config("gaming",ip,&code){eprintln!("No se pudo guardar configuracion: {}",e);}
 let state=Arc::new(Mutex::new(State{active:false,snapshot:Value::Null,updated:Instant::now(),events:Vec::new(),seq:0}));
 let copy=state.clone();
 thread::spawn(move||{for incoming in listener.incoming(){if let Ok(s)=incoming{serve(s,&copy,&code)}}});
 println!("En PC streaming abre http://{}:{}/ | mismo codigo | Ctrl+C para cerrar",ip,PORT);
 loop {
 let Some(mut core)=LmuDataBridgeCore::connect() else { {let mut st=state.lock().unwrap();st.active=false;st.snapshot=Value::Null;st.events.clear();st.updated=Instant::now();}thread::sleep(Duration::from_secs(1));continue};
 loop{
 let result=core.poll();
 let active=result.active;
 {let mut st=state.lock().unwrap();st.active=active;st.updated=Instant::now();st.snapshot=result.snapshot.map(|s|serde_json::to_value(s).unwrap_or(Value::Null)).unwrap_or(Value::Null);
 if !active {st.events.clear();}
 for e in result.events {st.seq+=1;let seq=st.seq;println!("{} | candidato={}",e.event_type,e.highlight_eligible);st.events.push(json!({"seq":seq,"event":e}));}
 if st.events.len()>40{let n=st.events.len()-40;st.events.drain(..n);}
 }
 if !active {break}
 thread::sleep(Duration::from_millis(100));
 }
 thread::sleep(Duration::from_millis(500));
 }
}

// Settings stay in the current Windows user's local application data directory.
// The LAN code is a local bearer credential, not a Twitch token. Use trusted LAN only.
fn valid_config(ip:std::net::Ipv4Addr,code:&str)->bool{
 ip.is_private() && (8..=64).contains(&code.len()) && code.bytes().all(|b|b.is_ascii_alphanumeric())
}
fn load_config(role:&str)->Option<(std::net::Ipv4Addr,String)>{
 if std::env::args().any(|a|a=="--config"){return None}
 let path=std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RisanAutoClips").join(format!("{}.json",role));
 let v:serde_json::Value=serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
 let ip=v.get("ip")?.as_str()?.parse().ok()?;
 let code=v.get("code")?.as_str()?.to_owned();
 if valid_config(ip,&code){Some((ip,code))}else{None}
}
fn save_config(role:&str,ip:std::net::Ipv4Addr,code:&str)->std::io::Result<()>{
 let root=std::env::var_os("LOCALAPPDATA").ok_or_else(||std::io::Error::new(std::io::ErrorKind::NotFound,"LOCALAPPDATA no disponible"))?;
 let dir=std::path::PathBuf::from(root).join("RisanAutoClips");
 std::fs::create_dir_all(&dir)?;
 std::fs::write(dir.join(format!("{}.json",role)),serde_json::json!({"ip":ip.to_string(),"code":code}).to_string())
}

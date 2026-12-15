use std::{io::{self, Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream, SocketAddr}, time::{Duration, Instant}};
const PAGE:&str=include_str!("index.html");
const CALLBACK:&str=include_str!("callback.html");
const WORKLET:&str=include_str!("voice.js");
fn prompt(s:&str)->String{print!("{}",s);io::stdout().flush().unwrap();let mut v=String::new();io::stdin().read_line(&mut v).unwrap();v.trim().to_string()}
fn response(s:&mut TcpStream,status:&str,typ:&str,body:&[u8]){let _=write!(s,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self' https://id.twitch.tv https://api.twitch.tv; frame-ancestors 'none'\r\n\r\n",status,typ,body.len());let _=s.write_all(body);}
fn fetch_lan(ip:Ipv4Addr,code:&str)->Result<Vec<u8>,String>{
 let addr=SocketAddr::from((ip,8797));let mut s=TcpStream::connect_timeout(&addr,Duration::from_millis(700)).map_err(|e|e.to_string())?;
 s.set_read_timeout(Some(Duration::from_millis(1000))).map_err(|e|e.to_string())?;
 s.set_write_timeout(Some(Duration::from_millis(700))).map_err(|e|e.to_string())?;
 write!(s,"GET /api/status HTTP/1.1\r\nHost: {}:8797\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",ip,code).map_err(|e|e.to_string())?;
 let mut data=Vec::new();let mut buf=[0u8;8192];let started=Instant::now();
 loop{if started.elapsed()>Duration::from_secs(2)||data.len()>512000{return Err("Respuesta demasiado larga o lenta".into())}match s.read(&mut buf){Ok(0)=>break,Ok(n)=>data.extend_from_slice(&buf[..n]),Err(e)=>return Err(e.to_string())}}
 let pos=data.windows(4).position(|w|w==b"\r\n\r\n").ok_or("HTTP invalido")?;
 let header=std::str::from_utf8(&data[..pos]).map_err(|e|e.to_string())?;
 if !header.starts_with("HTTP/1.1 200 "){return Err("LAN no autorizada o no disponible".into())}
 let body=data[pos+4..].to_vec();let _:serde_json::Value=serde_json::from_slice(&body).map_err(|e|e.to_string())?;Ok(body)
}
fn serve(mut s:TcpStream,ip:Ipv4Addr,code:&str){
 let _=s.set_read_timeout(Some(Duration::from_millis(700)));let _=s.set_write_timeout(Some(Duration::from_millis(1000)));
 let mut req=Vec::new();let mut buf=[0u8;1024];let started=Instant::now();
 while req.len()<8192&&started.elapsed()<Duration::from_secs(2){match s.read(&mut buf){Ok(0)|Err(_)=>return,Ok(n)=>{req.extend_from_slice(&buf[..n]);if req.windows(4).any(|w|w==b"\r\n\r\n"){break}}}}
 let Ok(req)=std::str::from_utf8(&req) else{return};
 if !req.contains("\r\n\r\n"){return}
 let host=req.lines().skip(1).find_map(|l|l.split_once(':').filter(|(k,_)|k.eq_ignore_ascii_case("host")).map(|(_,v)|v.trim()));
 if host!=Some("127.0.0.1:8798") && host!=Some("localhost:8798"){response(&mut s,"403 Forbidden","text/plain",b"Invalid host");return}
 if host==Some("localhost:8798"){
 let path=req.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>();
 if path.len()==3 && path[0]=="GET" && path[2]=="HTTP/1.1" && path[1].split('?').next()==Some("/"){response(&mut s,"200 OK","text/html; charset=utf-8",CALLBACK.as_bytes());}else{response(&mut s,"404 Not Found","text/plain",b"No encontrado");}
 return;
 }
 match req.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>().as_slice(){
 ["GET","/","HTTP/1.1"]=>response(&mut s,"200 OK","text/html; charset=utf-8",PAGE.as_bytes()),
 ["GET","/voice.js","HTTP/1.1"]=>response(&mut s,"200 OK","application/javascript",WORKLET.as_bytes()),
 ["GET","/api/status","HTTP/1.1"]=>{
 if req.lines().any(|l|l.eq_ignore_ascii_case("Sec-Fetch-Site: cross-site")){response(&mut s,"403 Forbidden","text/plain",b"Cross site denied");return}
 match fetch_lan(ip,code){Ok(body)=>response(&mut s,"200 OK","application/json",&body),Err(e)=>{let b=serde_json::json!({"error":e}).to_string();response(&mut s,"503 Service Unavailable","application/json",b.as_bytes())}}
 },_=>response(&mut s,"404 Not Found","text/plain",b"No encontrado")
 }
}
fn main(){
 println!("RISAN AUTOCLIPS FUSION v0.4 RC4 | simulacion por defecto, Twitch opcional");
 let (ip,code)=match load_config("streaming"){
 Some(c)=>{println!("Configuracion recuperada. Para cambiarla, usa --config.");c},
 None=>{
 let ip:Ipv4Addr=match prompt("IP LAN del PC gaming: ").parse(){Ok(i)=>i,Err(_)=>{let _=prompt("IP invalida. Enter para cerrar");return}};
 let code=prompt("Codigo de conexion LAN (8-64 letras/numeros): ");
 if !valid_config(ip,&code){let _=prompt("IP privada o codigo invalido. Enter para cerrar");return}
 (ip,code)
 }};
 let listener=match TcpListener::bind(("127.0.0.1",8798)){Ok(l)=>l,Err(e)=>{println!("{}",e);let _=prompt("Enter para cerrar");return}};
 if let Err(e)=save_config("streaming",ip,&code){eprintln!("No se pudo guardar configuracion: {}",e);}
 #[cfg(windows)] {let _=std::process::Command::new("cmd").args(["/C","start","","http://127.0.0.1:8798/"]).spawn();}
 println!("Abre http://127.0.0.1:8798/ en Chrome o Edge de este PC. Ctrl+C para cerrar.");
 for incoming in listener.incoming(){if let Ok(s)=incoming{serve(s,ip,&code)}}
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


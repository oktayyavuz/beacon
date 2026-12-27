//! Tailscale: kendi komutu üzerinden. `tailscale set --operator` verilmişse yönetici yetkisi gerekmez.
use serde_json::{Value, json};
use std::{path::Path, process::{Command, Stdio}, sync::Mutex, thread, time::{Duration, Instant}};
fn s(v: &Value) -> &str { v.as_str().unwrap_or_default() }
static SUREN: Mutex<Option<u32>> = Mutex::new(None);
/// `sn` içinde bitmezse durdurulur.
fn kos(a: &[&str], sn: u64, suren: bool) -> Result<String, String> {
    let mut c = Command::new("tailscale").args(a).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| "Tailscale kurulu değil.")?; if suren { *SUREN.lock().unwrap() = Some(c.id()); }
    let mut o = c.stdout.take().unwrap(); let mut e = c.stderr.take().unwrap(); let t1 = thread::spawn(move || { let mut s = String::new(); let _ = std::io::Read::read_to_string(&mut o, &mut s); s }); let t2 = thread::spawn(move || { let mut s = vec![]; let _ = std::io::Read::read_to_end(&mut e, &mut s); String::from_utf8_lossy(&s).into_owned() });
    let t = Instant::now(); let d = loop { if let Some(d) = c.try_wait().map_err(|h| h.to_string())? { break Some(d); } if t.elapsed() > Duration::from_secs(sn) { let _ = c.kill(); let _ = c.wait(); break None; } thread::sleep(Duration::from_millis(30)); };
    if suren { *SUREN.lock().unwrap() = None; } let (o, e) = (t1.join().unwrap_or_default(), t2.join().unwrap_or_default());
    match d { Some(d) if d.success() => Ok(o), None => Err("Tailscale yanıt vermedi.".into()), Some(d) if d.code().is_none() => Err("Vazgeçildi.".into()), _ => Err(cevir(&e)) }
}
pub fn vazgec() { if let Some(p) = *SUREN.lock().unwrap() { unsafe { libc::kill(p as i32, libc::SIGTERM); } } }
fn cevir(e: &str) -> String {
    let k = e.to_lowercase();
    if k.contains("operator") || k.contains("access denied") || k.contains("permission denied") { "Tailscale'i yönetme iznin yok. Bir kez şunu çalıştır: sudo tailscale set --operator=$USER".into() } else if k.contains("not running") || k.contains("failed to connect to local") { "Tailscale hizmeti çalışmıyor.".into() } else if k.contains("offline") || k.contains("no route") || k.contains("timed out") || k.contains("deadline") || k.contains("not reachable") { "Karşıdaki cihaza ulaşılamadı.".into() }
    else { e.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("Tailscale isteği başarısız oldu.").trim().to_string() }
}
/// 2026-12-27T08:00:00Z → saniye. Sıfır tarihler 0 olur.
fn zaman(t: &str) -> i64 { let p: Vec<i64> = t.split(|c: char| !c.is_ascii_digit()).take(6).filter_map(|x| x.parse().ok()).collect(); let [y, m, g, sa, d, sn] = p[..] else { return 0 }; if y < 1971 { return 0; } let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) }; let e = y2.div_euclid(400); let yo = y2 - e * 400; let gun = e * 146097 + yo * 365 + yo / 4 - yo / 100 + (153 * m2 + 2) / 5 + g - 1 - 719468; gun * 86400 + sa * 3600 + d * 60 + sn }
fn kisa(ad: &str, dns: &str) -> String { let k = dns.split('.').next().unwrap_or(""); if ad.is_empty() || ad == "localhost" { k.into() } else { ad.into() } }
pub fn kur(v: &Value) -> Value {
    let ben = s(&v["Self"]["ID"]); let cihaz = |p: &Value| json!({ "id": p["ID"], "ad": kisa(s(&p["HostName"]), s(&p["DNSName"])), "dns": s(&p["DNSName"]).trim_end_matches('.'), "ip": p["TailscaleIPs"][0], "os": p["OS"], "acik": p["Online"], "son": zaman(s(&p["LastSeen"])), "ben": s(&p["ID"]) == ben, "yol": if p["Active"] != true { "" } else if s(&p["CurAddr"]) != "" { "dogrudan" } else { "aktarici" }, "aktarici": p["Relay"], "dosya": p["TaildropTarget"] == 1 || s(&p["NoFileSharingReason"]) == "" && p["TaildropTarget"].is_null(), "cikisOlur": p["ExitNodeOption"], "cikis": p["ExitNode"], "al": p["RxBytes"], "ver": p["TxBytes"], "biter": zaman(s(&p["KeyExpiry"])) });
    let mut l: Vec<Value> = v["Peer"].as_object().into_iter().flatten().map(|(_, p)| cihaz(p)).collect(); l.sort_by_key(|c| (c["acik"] != true, s(&c["ad"]).to_lowercase()));
    let durum = match s(&v["BackendState"]) { "Running" => "acik", "Stopped" => "kapali", "NeedsLogin" | "NeedsMachineAuth" => "giris", "Starting" => "aciliyor", _ => "yok" };
    json!({ "var": true, "durum": durum, "ben": cihaz(&v["Self"]), "cihazlar": l, "uyari": v["Health"], "giris": v["AuthURL"], "ag": v["CurrentTailnet"]["Name"] })
}
pub fn oku() -> Value {
    match kos(&["status", "--json"], 8, false) { Ok(o) => match serde_json::from_str::<Value>(&o) { Ok(v) => { let mut v = kur(&v); if v["durum"] == "acik" { v["gelen"] = json!(gelen()); } v } Err(_) => json!({ "var": true, "durum": "yok" }) }, Err(h) if h.contains("kurulu değil") => json!({ "var": false }), Err(h) => json!({ "var": true, "durum": "yok", "neden": h }) }
}
/// Tailscale'in yerel soketinden okur. Komut çalıştırmaktan ucuzdur; arka plandaki bekçi bunu kullanır.
fn yerel(yol: &str) -> Option<Value> {
    use std::io::{Read, Write}; let y = std::env::var("BEACON_TAILSCALE").unwrap_or_else(|_| "/run/tailscale/tailscaled.sock".into());
    let mut s = std::os::unix::net::UnixStream::connect(y).ok()?; s.set_read_timeout(Some(Duration::from_secs(4))).ok()?; s.write_all(format!("GET /localapi/v0/{yol} HTTP/1.0\r\nHost: local-tailscaled.sock\r\n\r\n").as_bytes()).ok()?;
    let mut b = vec![]; s.read_to_end(&mut b).ok()?; let b = String::from_utf8_lossy(&b); let (bas, g) = b.split_once("\r\n\r\n")?; if !bas.lines().next()?.contains(" 200") { return None; } serde_json::from_str(g.trim()).ok()
}
/// Gelen kutusunda bekleyen dosya sayısı
pub fn gelen() -> usize { yerel("files/").and_then(|v| v.as_array().map(Vec::len)).unwrap_or(0) }
/// Ucuz okuma; soket yoksa komuta döner.
pub fn hafif() -> Value { yerel("status").map(|v| kur(&v)).unwrap_or_else(oku) }
fn isaret() -> std::path::PathBuf { std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "/tmp".into()).join("beacon-ts-kapali") }
/// Kullanıcı Beacon'dan bilerek mi kapattı? Öyleyse bekçi haber vermez.
pub fn bilerek() -> bool { isaret().exists() }
pub fn ac(acik: bool) -> Result<(), String> { if acik { let _ = std::fs::remove_file(isaret()); } else { let _ = std::fs::write(isaret(), ""); } kos(if acik { &["up", "--timeout=20s"] } else { &["down"] }, 25, false).map(|_| ()) }
pub fn cikis(ip: &str) -> Result<(), String> { kos(&["set", &format!("--exit-node={ip}")], 15, false).map(|_| ()) }
pub fn gonder(dosyalar: &[String], ip: &str) -> Result<(), String> { if dosyalar.is_empty() { return Err("Dosya seçilmedi.".into()); } for d in dosyalar { if !Path::new(d).is_file() { return Err(format!("Yalnız dosya gönderilebilir: {}", Path::new(d).file_name().unwrap_or_default().to_string_lossy())); } } let h = format!("{ip}:"); let mut a = vec!["file", "cp", "--"]; a.extend(dosyalar.iter().map(String::as_str)); a.push(&h); kos(&a, 86400, true).map(|_| ()) }
pub fn al(klasor: &Path) -> Result<(), String> { std::fs::create_dir_all(klasor).map_err(|h| h.to_string())?; kos(&["file", "get", "--conflict=rename", &klasor.to_string_lossy()], 3600, false).map(|_| ()) }
#[cfg(test)] mod t {
    use super::*;
    #[test] fn zamanlar() { assert_eq!(zaman("2026-12-27T08:30:05.123Z"), 1798360205); assert_eq!(zaman("0001-01-01T00:00:00Z"), 0); assert_eq!(zaman("2024-02-29T00:00:00Z"), 1709164800); assert_eq!(zaman(""), 0); }
    #[test] fn liste() { let v = kur(&json!({ "BackendState": "Running", "Self": { "ID": "1", "HostName": "pc", "Online": true, "TailscaleIPs": ["100.1.1.1"] }, "Peer": { "a": { "ID": "2", "HostName": "Zed", "Online": false, "LastSeen": "2026-12-27T08:30:05Z" }, "b": { "ID": "3", "HostName": "localhost", "DNSName": "telefon.x.ts.net.", "Online": true, "Active": true, "CurAddr": "", "Relay": "fra", "TaildropTarget": 1 } } })); assert_eq!(v["cihazlar"][0]["ad"], "telefon"); assert_eq!((&v["cihazlar"][0]["yol"], &v["cihazlar"][0]["dosya"]), (&json!("aktarici"), &json!(true))); assert_eq!(v["cihazlar"][1]["ad"], "Zed"); }
    #[test] fn sozler() { assert!(cevir("Access denied: file access denied\n").contains("--operator")); assert_eq!(cevir("a\nson satır\n"), "son satır"); }
}

//! Bluetooth: BlueZ. Kulaklığın ses kalitesi PipeWire'ın kart profilinden okunur.
use crate::hat::{self, Hata, Nesneler};
use serde_json::{Value, json};
use std::{process::Command, sync::{Mutex, OnceLock, atomic::{AtomicBool, Ordering::Relaxed}}, task::{Poll, Waker}, thread, time::{Duration, Instant}};
use zbus::OwnedObjectPath;

const BZ: &str = "org.bluez"; const AY: &str = "org.bluez.Device1"; const AD: &str = "org.bluez.Adapter1";
fn s(v: &Value) -> &str { v.as_str().unwrap_or_default() }
/// Ses kalitesi seçenekleri: (profil, kod adı, mikrofonlu mu)
fn sesler(kartlar: &Value, adres: &str) -> Value {
    let Some(k) = kartlar.as_array().into_iter().flatten().find(|k| s(&k["properties"]["api.bluez5.address"]).eq_ignore_ascii_case(adres)) else { return Value::Null };
    let mut l: Vec<Value> = k["profiles"].as_object().into_iter().flatten().filter(|(a, p)| p["available"] != false && a.as_str() != "off").map(|(a, p)| { let kod = s(&p["description"]).rsplit_once('(').map_or("", |x| x.1).trim_end_matches(')').rsplit_once(", ").map_or("", |x| x.1).split(' ').next_back().unwrap_or("").to_uppercase(); json!({ "profil": a, "kod": kod, "mik": a.starts_with("headset") || a.starts_with("handsfree"), "sira": p["priority"] }) }).collect();
    l.sort_by_key(|p| (p["mik"] == true, std::cmp::Reverse(p["sira"].as_u64().unwrap_or(0)))); json!({ "kart": k["name"], "etkin": k["active_profile"], "secenek": l })
}
pub fn kur(o: &Nesneler, kartlar: &Value) -> Value {
    let Some((y, a)) = o.iter().filter_map(|(y, x)| Some((y, x.get(AD)?))).min_by_key(|x| x.0) else { return json!({ "var": false }) };
    let mut l: Vec<Value> = o.iter().filter(|(p, _)| p.starts_with(y.as_str())).filter_map(|(p, x)| {
        let c = x.get(AY)?; let esli = c["Paired"] == true; let ad = s(&c["Alias"]); let adsiz = c["Name"].is_null(); if !esli && (adsiz || c["RSSI"].is_null() && c["Connected"] != true) { return None; }
        Some(json!({ "yol": p, "ad": if adsiz { s(&c["Address"]) } else { ad }, "simge": c["Icon"], "bagli": c["Connected"], "esli": esli, "guven": c["Trusted"], "guc": c["RSSI"], "sarj": x.get("org.bluez.Battery1").map(|b| &b["Percentage"]), "ses": if c["Connected"] == true { sesler(kartlar, s(&c["Address"])) } else { Value::Null } }))
    }).collect();
    l.sort_by_key(|c| (c["bagli"] != true, c["esli"] != true, std::cmp::Reverse(c["guc"].as_i64().unwrap_or(-200) / 12), s(&c["ad"]).to_lowercase()));
    json!({ "var": true, "yol": y, "acik": a["Powered"], "tariyor": a["Discovering"], "aygitlar": l })
}
fn kartlar() -> Value { Command::new("pactl").args(["-f", "json", "list", "cards"]).env("LC_ALL", "C.UTF-8").output().ok().and_then(|o| serde_json::from_slice(&o.stdout).ok()).unwrap_or_default() }
pub fn oku() -> Result<Value, String> {
    let o = match hat::nesneler(BZ, "/") { Ok(o) => o, Err(h) if h.ad.contains("ServiceUnknown") || h.ad.contains("NameHasNoOwner") => return Ok(json!({ "var": false, "hizmet": false })), Err(h) => return Err(h.metin) };
    let bagli = o.values().any(|x| x.get(AY).is_some_and(|c| c["Connected"] == true)); Ok(kur(&o, &if bagli { kartlar() } else { Value::Null }))
}
fn soyle(h: Hata) -> String {
    let m = h.metin.to_lowercase(); let v = |l: &[&str]| l.iter().any(|x| m.contains(x) || h.ad.to_lowercase().contains(x));
    if v(&["notready", "not-powered", "not ready"]) { "Bluetooth kapalı." } else if v(&["key-missing"]) { "Eşleşme bozulmuş. Aygıtı unutup yeniden eşleştir." } else if v(&["authenticationcanceled", "authenticationrejected"]) { "Eşleştirme onaylanmadı." } else if v(&["authentication"]) { "Eşleştirilemedi. Aygıtı eşleştirme kipine alıp yeniden dene." }
    else if v(&["timeout", "host is down", "page", "noreply"]) { "Aygıt yanıt vermiyor. Açık ve yakında mı, başka bir telefona bağlı mı, ona bak." } else if v(&["profile-unavailable", "protocol not available"]) { "Ses hizmeti bu aygıta hazır değil. Birkaç saniye sonra yeniden dene." } else if v(&["inprogress", "busy"]) { "Aygıtla zaten bir işlem sürüyor." } else if v(&["doesnotexist", "unknownobject", "unknownmethod"]) { "Aygıt artık görünmüyor. Yeniden ara." } else { return if h.metin.is_empty() { "Bluetooth isteği başarısız oldu.".into() } else { h.metin } }.into()
}
pub fn guc(adaptor: &str, acik: bool) -> Result<(), String> {
    if acik { let _ = Command::new("rfkill").args(["unblock", "bluetooth"]).output(); }
    // Engel kalktıktan sonra bağdaştırıcının hazır olması bir an sürer.
    let mut son = Ok(()); for _ in 0..8 { son = hat::yaz(BZ, adaptor, AD, "Powered", acik); if son.is_ok() { break; } thread::sleep(Duration::from_millis(250)); } son.map_err(soyle)
}
pub fn tara(adaptor: &str, acik: bool) -> Result<(), String> { match hat::cagir(BZ, adaptor, AD, if acik { "StartDiscovery" } else { "StopDiscovery" }, &()) { Err(h) if acik && !h.ad.contains("InProgress") => Err(soyle(h)), _ => Ok(()) } }
pub fn baglan(y: &str) -> Result<(), String> { hat::cagir(BZ, y, AY, "Connect", &()).map(|_| ()).map_err(soyle) }
pub fn kes(y: &str) -> Result<(), String> { hat::cagir(BZ, y, AY, "Disconnect", &()).map(|_| ()).map_err(soyle) }
pub fn guven(y: &str, v: bool) -> Result<(), String> { hat::yaz(BZ, y, AY, "Trusted", v).map_err(soyle) }
pub fn unut(adaptor: &str, y: &str) -> Result<(), String> { hat::cagir(BZ, adaptor, AD, "RemoveDevice", &(hat::yol(y)?,)).map(|_| ()).map_err(soyle) }
/// Takılan aygıt: bağı tamamen kapatıp yeniden kurar. Eşleşmeye dokunmaz.
pub fn yenile(y: &str) -> Result<(), String> {
    let _ = kes(y); let t = Instant::now(); while t.elapsed() < Duration::from_secs(5) && hat::ozellik(BZ, y, AY, "Connected").is_ok_and(|v| v == json!(true)) { thread::sleep(Duration::from_millis(150)); }
    thread::sleep(Duration::from_millis(1200)); let mut son = baglan(y); if son.is_err() { thread::sleep(Duration::from_secs(2)); son = baglan(y); } son
}
pub fn ses(kart: &str, profil: &str) -> Result<(), String> { let o = Command::new("pactl").args(["set-card-profile", kart, profil]).output().map_err(|_| "pactl bulunamadı.")?; if o.status.success() { Ok(()) } else { Err("Ses kalitesi değiştirilemedi. Kulaklık bunu şu an desteklemiyor olabilir.".into()) } }

/* Eşleştirme: aygıt kod isterse soru arayüze gider, cevabı beklenir. */
struct Bekleyen { cevap: Option<Option<String>>, uyan: Option<Waker> }
static SORU: Mutex<Option<Bekleyen>> = Mutex::new(None);
type Soran = Box<dyn Fn(Value) + Send + Sync>;
static SORAN: OnceLock<Soran> = OnceLock::new();
pub fn soran(f: impl Fn(Value) + Send + Sync + 'static) { let _ = SORAN.set(Box::new(f)); }
/// `None` vazgeçmek demektir.
pub fn cevapla(c: Option<String>) { if let Some(b) = SORU.lock().unwrap().as_mut() { b.cevap = Some(c); if let Some(w) = b.uyan.take() { w.wake(); } } }
async fn sor(v: Value) -> Result<String, EsHata> {
    *SORU.lock().unwrap() = Some(Bekleyen { cevap: None, uyan: None }); let Some(f) = SORAN.get() else { return Err(EsHata::Rejected(String::new())) }; f(v);
    let c = std::future::poll_fn(|cx| { let mut g = SORU.lock().unwrap(); match g.as_mut() { None => Poll::Ready(None), Some(b) => match b.cevap.take() { Some(c) => Poll::Ready(c), None => { b.uyan = Some(cx.waker().clone()); Poll::Pending } } } }).await;
    *SORU.lock().unwrap() = None; c.ok_or_else(|| EsHata::Rejected(String::new()))
}
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum EsHata { #[zbus(error)] ZBus(zbus::Error), Rejected(String) }
struct Es;
#[zbus::interface(name = "org.bluez.Agent1")]
impl Es {
    async fn request_confirmation(&self, _y: OwnedObjectPath, kod: u32) -> Result<(), EsHata> { sor(json!({ "tur": "onay", "kod": format!("{kod:06}") })).await.map(|_| ()) }
    async fn request_authorization(&self, _y: OwnedObjectPath) -> Result<(), EsHata> { sor(json!({ "tur": "izin" })).await.map(|_| ()) }
    async fn authorize_service(&self, _y: OwnedObjectPath, _u: String) {}
    async fn request_pin_code(&self, _y: OwnedObjectPath) -> Result<String, EsHata> { sor(json!({ "tur": "pin" })).await }
    async fn request_passkey(&self, _y: OwnedObjectPath) -> Result<u32, EsHata> { sor(json!({ "tur": "sayi" })).await?.trim().parse().map_err(|_| EsHata::Rejected(String::new())) }
    async fn display_passkey(&self, _y: OwnedObjectPath, kod: u32, _girilen: u16) { if let Some(f) = SORAN.get() { f(json!({ "tur": "goster", "kod": format!("{kod:06}") })); } }
    async fn display_pin_code(&self, _y: OwnedObjectPath, kod: String) { if let Some(f) = SORAN.get() { f(json!({ "tur": "goster", "kod": kod })); } }
    async fn cancel(&self) { cevapla(None); if let Some(f) = SORAN.get() { f(json!({ "tur": "bitti" })); } }
    async fn release(&self) {}
}
pub fn eslestir(adaptor: &str, y: &str) -> Result<(), String> {
    static VAR: AtomicBool = AtomicBool::new(false);
    if !VAR.swap(true, Relaxed) { let c = hat::hat()?; let yol = "/io/github/oktayyavuz/beacon/es"; let _ = zbus::block_on(c.object_server().at(yol, Es)); if let Err(h) = hat::cagir(BZ, "/org/bluez", "org.bluez.AgentManager1", "RegisterAgent", &(hat::yol(yol)?, "KeyboardDisplay")) { VAR.store(false, Relaxed); return Err(soyle(h)); } }
    let r = hat::cagir(BZ, y, AY, "Pair", &()); if let Some(f) = SORAN.get() { f(json!({ "tur": "bitti" })); }
    match r { Err(h) if !h.ad.contains("AlreadyExists") => return Err(soyle(h)), _ => {} }
    let _ = tara(adaptor, false); guven(y, true)?; baglan(y).map_err(|h| format!("Eşleşti ama bağlanamadı. {h}"))
}
pub fn eslesme_vazgec(y: &str) { cevapla(None); let _ = hat::cagir(BZ, y, AY, "CancelPairing", &()); }
#[cfg(test)] mod t {
    use super::*;
    #[test] fn liste() {
        let c = |ad: Option<&str>, es: bool, ba: bool, r: Option<i32>| json!({ AY: { "Address": "AA:BB", "Alias": ad.unwrap_or("AA-BB"), "Name": ad, "Paired": es, "Connected": ba, "RSSI": r } });
        let mut o = json!({ "/h": { AD: { "Powered": true, "Discovering": false } }, "/h/1": c(Some("Uzak"), false, false, Some(-90)), "/h/2": c(Some("Kulaklık"), true, true, None), "/h/3": c(None, false, false, Some(-20)), "/h/4": c(Some("Eski"), false, false, None), "/h/5": c(Some("Yakın"), false, false, Some(-40)) }); o["/h/2"]["org.bluez.Battery1"] = json!({ "Percentage": 60 });
        let k = json!([{ "name": "bluez_card.AA_BB", "active_profile": "a2dp-sink", "properties": { "api.bluez5.address": "aa:bb" }, "profiles": { "off": {}, "a2dp-sink": { "description": "High Fidelity Playback (A2DP Sink, codec AAC)", "priority": 130, "available": true }, "headset-head-unit": { "description": "Headset Head Unit (HSP/HFP, çözücü mSBC)", "priority": 200, "available": true } } }]);
        let v = kur(o.as_object().unwrap(), &k); let l = v["aygitlar"].as_array().unwrap(); assert_eq!(l.iter().map(|x| s(&x["ad"])).collect::<Vec<_>>(), ["Kulaklık", "Yakın", "Uzak"]); assert_eq!((&l[0]["sarj"], s(&l[0]["ses"]["secenek"][0]["kod"]), s(&l[0]["ses"]["secenek"][1]["kod"])), (&json!(60), "AAC", "MSBC"));
    }
    #[test] fn yok() { assert_eq!(kur(&Nesneler::new(), &Value::Null)["var"], false); }
}

//! Kablo, Wi-Fi ve VPN: NetworkManager. Yönetici yetkisi gerekmez.
use crate::hat::{self, Ayarlar, Hata, Nesneler, d};
use serde_json::{Map, Value, json};
use std::{collections::HashMap, sync::{Mutex, atomic::{AtomicBool, Ordering::Relaxed}}, thread, time::{Duration, Instant}};

const NM: &str = "org.freedesktop.NetworkManager"; const KOK: &str = "/org/freedesktop/NetworkManager";
const AYARLAR: &str = "/org/freedesktop/NetworkManager/Settings"; const BAG: &str = "org.freedesktop.NetworkManager.Settings.Connection";
fn n(v: &Value) -> u64 { v.as_u64().unwrap_or(0) }
fn s(v: &Value) -> &str { v.as_str().unwrap_or_default() }
fn metin(v: &Value) -> String { let b: Vec<u8> = v.as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as u8).collect(); String::from_utf8_lossy(&b).into_owned() }
fn al<'a>(o: &'a Nesneler, y: &str, a: &str) -> &'a Value { o.get(y).and_then(|x| x.get(a)).unwrap_or(&Value::Null) }

/// Ağın güvenliği: acik, parola, wpa3, kurumsal, wep
pub fn guvenlik(bayrak: u64, wpa: u64, rsn: u64) -> &'static str {
    let h = wpa | rsn;
    if h & 0x200 != 0 { "kurumsal" } else if h & 0x100 != 0 { "parola" } else if h & 0x400 != 0 { "wpa3" } else if h & 0x800 != 0 { "acik" } else if h == 0 && bayrak & 1 != 0 { "wep" } else { "acik" }
}
pub fn bant(f: u64) -> &'static str { match f { 0..3000 => "2,4 GHz", 3000..5925 => "5 GHz", _ => "6 GHz" } }
/// NetworkManager'ın nedenlerinden kullanıcının anlayacağı söz
pub fn neden(r: u64) -> &'static str {
    match r { 7 | 8 | 9 | 10 | 11 => "Parola kabul edilmedi.", 5 | 15 | 16 | 17 => "Ağa girildi ama adres alınamadı. Modemi yeniden başlatmak çoğu zaman çözer.", 53 => "Ağ bulunamadı, kapsama dışında olabilir.", 40 => "Kablo takılı değil.", 36 => "Aygıt çıkarıldı.", 39 => "Bağlantı kesildi.", _ => "Bağlanılamadı." }
}
fn ip(o: &Nesneler, a: &Value) -> Value {
    let c = al(o, s(&a["Ip4Config"]), &format!("{NM}.IP4Config")); let dns: Vec<&str> = c["NameserverData"].as_array().into_iter().flatten().map(|x| s(&x["address"])).collect();
    json!({ "ip": s(&c["AddressData"][0]["address"]), "gecit": s(&c["Gateway"]), "dns": dns })
}
/// Okunan nesnelerden panelin göreceği hâl. `kayit`: bağlantı yolu → ayarları
pub fn kur(o: &Nesneler, kayit: &Map<String, Value>) -> Value {
    let nm = al(o, KOK, NM); let etkin: Vec<(&String, &Value)> = o.iter().filter_map(|(y, x)| Some((y, x.get(&format!("{NM}.Connection.Active"))?))).collect();
    let (mut kablo, mut wifi, mut aglar) = (vec![], Value::Null, vec![]); let mut aygitlar: Vec<&String> = o.keys().filter(|y| y.contains("/Devices/")).collect(); aygitlar.sort();
    for y in aygitlar {
        let a = al(o, y, &format!("{NM}.Device")); let ak = etkin.iter().find(|(e, _)| e.as_str() == s(&a["ActiveConnection"])).map(|x| x.1).unwrap_or(&Value::Null);
        match n(&a["DeviceType"]) {
            1 => { let w = al(o, y, &format!("{NM}.Device.Wired")); let mut v = ip(o, a); v["yol"] = json!(y); v["ad"] = a["Interface"].clone(); v["durum"] = a["State"].clone(); v["takili"] = w["Carrier"].clone(); v["hiz"] = w["Speed"].clone(); v["baglanti"] = ak["Id"].clone(); v["kayit"] = ak["Connection"].clone(); kablo.push(v); }
            2 if wifi.is_null() => {
                let w = al(o, y, &format!("{NM}.Device.Wireless")); wifi = ip(o, a); wifi["yol"] = json!(y); wifi["ad"] = a["Interface"].clone(); wifi["durum"] = a["State"].clone(); wifi["hiz"] = json!(n(&w["Bitrate"]) / 1000); wifi["taranan"] = w["LastScan"].clone(); wifi["kayit"] = ak["Connection"].clone(); wifi["baglanti"] = ak["Id"].clone();
                let bagli = s(&w["ActiveAccessPoint"]); let mut m: HashMap<(String, bool), Value> = HashMap::new();
                for p in w["AccessPoints"].as_array().into_iter().flatten().map(s) {
                    let q = al(o, p, &format!("{NM}.AccessPoint")); let ad = metin(&q["Ssid"]); if ad.is_empty() { continue; }
                    let g = guvenlik(n(&q["Flags"]), n(&q["WpaFlags"]), n(&q["RsnFlags"])); let v = json!({ "ad": ad, "guc": q["Strength"], "guvenlik": g, "bant": bant(n(&q["Frequency"])), "yol": p, "bagli": p == bagli && n(&a["State"]) == 100, "baglaniyor": p == bagli && (40..100).contains(&n(&a["State"])) });
                    // Aynı adı yayan noktalardan bağlı olan, yoksa en güçlüsü gösterilir.
                    let e = m.entry((ad, g == "acik")).or_insert_with(|| v.clone()); if e["bagli"] != true && e["baglaniyor"] != true && (v["bagli"] == true || v["baglaniyor"] == true || n(&v["guc"]) > n(&e["guc"])) { *e = v; }
                }
                aglar = m.into_values().collect();
            }
            _ => {}
        }
    }
    let ssid = |k: &Value| metin(&k["802-11-wireless"]["ssid"]);
    let mut kayitli = vec![];
    for (y, k) in kayit { if s(&k["connection"]["type"]) != "802-11-wireless" || s(&k["802-11-wireless"]["mode"]) == "ap" { continue; } let ad = ssid(k); if ad.is_empty() { continue; }
        let acik = k.get("802-11-wireless-security").is_none(); if let Some(a) = aglar.iter_mut().find(|a| s(&a["ad"]) == ad && (a["guvenlik"] == "acik") == acik) { if a["kayit"].is_null() || s(&wifi["kayit"]) == y { a["kayit"] = json!(y); } }
        kayitli.push(json!({ "ad": ad, "yol": y, "son": k["connection"]["timestamp"], "kendi": k["connection"]["autoconnect"] != false, "guvenlik": if acik { "acik" } else { "parola" } })); }
    aglar.sort_by_key(|a| (a["bagli"] != true, a["kayit"].is_null(), std::cmp::Reverse(n(&a["guc"])), s(&a["ad"]).to_string())); kayitli.sort_by_key(|k| std::cmp::Reverse(n(&k["son"])));
    let mut vpn: Vec<Value> = kayit.iter().filter(|(_, k)| matches!(s(&k["connection"]["type"]), "vpn" | "wireguard")).map(|(y, k)| { let e = etkin.iter().find(|(_, e)| s(&e["Connection"]) == y); json!({ "ad": k["connection"]["id"], "yol": y, "etkin": e.map(|e| e.0), "durum": e.map_or(0, |e| n(&e.1["State"])), "tur": if s(&k["connection"]["type"]) == "wireguard" { "WireGuard".to_string() } else { s(&k["vpn"]["service-type"]).rsplit('.').next().unwrap_or("").to_string() } }) }).collect(); vpn.sort_by_key(|v| s(&v["ad"]).to_lowercase());
    json!({ "var": true, "kablo": kablo, "wifi": wifi, "aglar": aglar, "kayitli": kayitli, "vpn": vpn, "wifiAcik": nm["WirelessEnabled"], "donanim": nm["WirelessHardwareEnabled"], "baglanti": nm["Connectivity"] })
}
fn hepsi() -> Result<Nesneler, String> { hat::nesneler(NM, "/org/freedesktop").map_err(|h| if h.ad.contains("ServiceUnknown") || h.ad.contains("NameHasNoOwner") { "NetworkManager çalışmıyor.".into() } else { h.metin }) }
pub fn oku() -> Result<Value, String> {
    let o = hepsi()?; let mut k = Map::new();
    for y in hat::cagir(NM, AYARLAR, "org.freedesktop.NetworkManager.Settings", "ListConnections", &())?.as_array().into_iter().flatten().map(s) { if let Ok(v) = hat::cagir(NM, y, BAG, "GetSettings", &()) { k.insert(y.into(), v); } }
    Ok(kur(&o, &k))
}
pub fn wifi_ac(acik: bool) -> Result<(), String> { Ok(hat::yaz(NM, KOK, NM, "WirelessEnabled", acik)?) }
pub fn tara(aygit: &str) -> Result<(), String> { match hat::cagir(NM, aygit, &format!("{NM}.Device.Wireless"), "RequestScan", &(HashMap::<String, zbus::OwnedVariant>::new(),)) { Ok(_) => Ok(()), Err(h) if h.ad.contains("NotAllowed") => Ok(()), Err(h) => Err(h.metin) } }

/// Yanlış parolada Plasma'nın penceresi açılmasın diye bizim başlattığımız bağlantının parola sorusunu biz kapatırız.
struct Vekil;
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.freedesktop.NetworkManager.SecretAgent")]
enum VekilHata { #[zbus(error)] ZBus(zbus::Error), UserCanceled(String), NoSecrets(String) }
#[zbus::interface(name = "org.freedesktop.NetworkManager.SecretAgent")]
impl Vekil {
    fn get_secrets(&self, _ayar: Ayarlar, _yol: hat_yol::Yol, _ad: String, _ipucu: Vec<String>, bayrak: u32) -> Result<Ayarlar, VekilHata> { if bayrak & 2 != 0 { Err(VekilHata::UserCanceled("yeni parola gerekli".into())) } else { Err(VekilHata::NoSecrets(String::new())) } }
    fn cancel_get_secrets(&self, _yol: hat_yol::Yol, _ad: String) {}
    fn save_secrets(&self, _ayar: Ayarlar, _yol: hat_yol::Yol) {}
    fn delete_secrets(&self, _ayar: Ayarlar, _yol: hat_yol::Yol) {}
}
mod hat_yol { pub type Yol = zbus::OwnedObjectPath; }
fn vekil() {
    static VAR: AtomicBool = AtomicBool::new(false); if VAR.swap(true, Relaxed) { return; }
    let t = || -> Result<(), String> { let c = hat::hat()?; zbus::block_on(c.object_server().at("/org/freedesktop/NetworkManager/SecretAgent", Vekil)).map_err(|h| h.to_string())?; hat::cagir(NM, "/org/freedesktop/NetworkManager/AgentManager", &format!("{NM}.AgentManager"), "Register", &("io.github.oktayyavuz.beacon",))?; Ok(()) };
    if t().is_err() { VAR.store(false, Relaxed); }
}
static VAZGEC: Mutex<Option<String>> = Mutex::new(None);
/// Süren bağlanmayı bırakır.
pub fn vazgec() { if let Some(y) = VAZGEC.lock().unwrap().take() { let _ = kes(&y); } }
/// Bağlantı kurulana ya da neden kurulamadığı belli olana kadar bekler.
fn bekle(etkin: &str, aygit: &str) -> Result<(), String> {
    let t = Instant::now(); *VAZGEC.lock().unwrap() = Some(etkin.into()); let bitir = |r| { *VAZGEC.lock().unwrap() = None; r };
    loop {
        // Kopan bağlantının nesnesi hemen silinir; neden aygıtta kalır.
        let d = hat::ozellik(NM, etkin, &format!("{NM}.Connection.Active"), "State").map(|v| n(&v)).unwrap_or(4); if d == 2 { return bitir(Ok(())); }
        if d >= 3 { if VAZGEC.lock().unwrap().is_none() { return Err("Vazgeçildi.".into()); } let r = if aygit.is_empty() { 0 } else { hat::ozellik(NM, aygit, &format!("{NM}.Device"), "StateReason").map(|v| n(&v[1])).unwrap_or(0) }; return bitir(Err(neden(r).into())); }
        if t.elapsed() > Duration::from_secs(60) { let _ = kes(etkin); return bitir(Err("Ağ bir dakika içinde yanıt vermedi.".into())); }
        thread::sleep(Duration::from_millis(150));
    }
}
fn izin(h: Hata) -> String { if h.ad.contains("PermissionDenied") { "Buna iznin yok. Bağlantıyı başka bir kullanıcı ya da yönetici eklemiş olabilir.".into() } else if h.ad.contains("UnknownConnection") || h.ad.contains("UnknownObject") || h.ad.contains("UnknownMethod") { "Bu bağlantı artık yok.".into() } else if h.ad.contains("InvalidProperty") && h.metin.contains("psk") { "Parola en az 8, en çok 63 harf olmalı.".into() } else { h.metin } }
/// Kayıtlı bağlantıyı açar; parola verilirse önce onu değiştirir.
pub fn ac(kayit: &str, aygit: &str, parola: Option<&str>) -> Result<(), String> {
    vekil();
    if let Some(p) = parola { parola_yaz(kayit, p)?; }
    let v = hat::cagir(NM, KOK, NM, "ActivateConnection", &(hat::yol(kayit)?, hat::yol(if aygit.is_empty() { "/" } else { aygit })?, hat::yol("/")?)).map_err(izin)?; bekle(s(&v), aygit)
}
/// Ayarlar gizli kısımlarıyla okunup geri yazılır; yalnız istenen değişir.
fn degistir(kayit: &str, f: impl FnOnce(&mut Ayarlar)) -> Result<(), String> {
    let c = hat::hat()?; let m = zbus::block_on(c.call_method(Some(NM), kayit, Some(BAG), "GetSettings", &())).map_err(|_| "Bu bağlantı artık yok.")?; let mut a: Ayarlar = m.body().deserialize().map_err(|h| h.to_string())?;
    for b in ["802-11-wireless-security", "802-1x"] { if a.contains_key(b) && let Ok(m) = zbus::block_on(c.call_method(Some(NM), kayit, Some(BAG), "GetSecrets", &(b,))) && let Ok(g) = m.body().deserialize::<Ayarlar>() { for (x, y) in g { a.entry(x).or_default().extend(y); } } }
    // Eski biçimli adres alanları yenileriyle çakışmasın.
    for b in ["ipv4", "ipv6"] { if let Some(x) = a.get_mut(b) { x.remove("addresses"); x.remove("routes"); } }
    f(&mut a); hat::cagir(NM, kayit, BAG, "Update", &(a,)).map_err(izin)?; Ok(())
}
fn parola_yaz(kayit: &str, p: &str) -> Result<(), String> { parola_uygun(p)?; let p = p.to_string(); degistir(kayit, |a| { let g = a.entry("802-11-wireless-security".into()).or_default(); g.insert("psk".into(), d(p)); g.insert("psk-flags".into(), d(0u32)); }) }
fn parola_uygun(p: &str) -> Result<(), String> { let l = p.len(); if (8..=63).contains(&l) || (l == 64 && p.bytes().all(|b| b.is_ascii_hexdigit())) { Ok(()) } else { Err("Parola en az 8, en çok 63 harf olmalı.".into()) } }
/// Yeni ağa bağlanır. Olmazsa eklediği kaydı siler, geride yanlış parolalı bağlantı kalmaz.
pub fn baglan(aygit: &str, nokta: &str, ad: &str, guv: &str, parola: &str, gizli: bool) -> Result<(), String> {
    vekil(); if ad.is_empty() || ad.len() > 32 { return Err("Ağın adını yaz.".into()); }
    if matches!(guv, "kurumsal" | "wep") { return Err("Bu ağ kullanıcı adı ya da sertifika istiyor. Onu Plasma'nın ağ ayarlarından eklemen gerekir.".into()); }
    let mut w = HashMap::from([("ssid".to_string(), d(ad.as_bytes().to_vec()))]); if gizli { w.insert("hidden".into(), d(true)); }
    let mut a: Ayarlar = HashMap::from([("connection".to_string(), HashMap::from([("id".to_string(), d(ad.to_string())), ("type".into(), d("802-11-wireless".to_string()))])), ("802-11-wireless".into(), w)]);
    if guv != "acik" { parola_uygun(parola)?; a.insert("802-11-wireless-security".into(), HashMap::from([("key-mgmt".to_string(), d(if guv == "wpa3" { "sae" } else { "wpa-psk" }.to_string())), ("psk".into(), d(parola.to_string()))])); }
    let v = hat::cagir(NM, KOK, NM, "AddAndActivateConnection", &(a, hat::yol(aygit)?, hat::yol(if nokta.is_empty() { "/" } else { nokta })?)).map_err(izin)?;
    bekle(s(&v[1]), aygit).inspect_err(|_| { let _ = hat::cagir(NM, s(&v[0]), BAG, "Delete", &()); })
}
pub fn kes(etkin: &str) -> Result<(), String> { hat::cagir(NM, KOK, NM, "DeactivateConnection", &(hat::yol(etkin)?,)).map_err(izin)?; Ok(()) }
/// Aygıtı bırakır; elle yeniden bağlanana kadar kendiliğinden bağlanmaz.
pub fn birak(aygit: &str) -> Result<(), String> { hat::cagir(NM, aygit, &format!("{NM}.Device"), "Disconnect", &()).map_err(izin)?; Ok(()) }
pub fn unut(kayit: &str) -> Result<(), String> { hat::cagir(NM, kayit, BAG, "Delete", &()).map_err(izin)?; Ok(()) }
pub fn kendi(kayit: &str, acik: bool) -> Result<(), String> { degistir(kayit, |a| { a.entry("connection".into()).or_default().insert("autoconnect".into(), d(acik)); }) }
/// DNS sunucularını değiştirir; boş liste modemin verdiğine döner. Bağlantı kopmadan uygulanır.
pub fn dns(kayit: &str, aygit: &str, l: &[String]) -> Result<(), String> {
    let v4: Vec<String> = l.iter().filter(|x| x.parse::<std::net::Ipv4Addr>().is_ok()).cloned().collect(); if v4.len() != l.len() { return Err("DNS adresi geçersiz.".into()); }
    degistir(kayit, |a| for b in ["ipv4", "ipv6"] { let x = a.entry(b.into()).or_default(); x.remove("dns"); x.remove("dns-data"); if b == "ipv4" && !v4.is_empty() { x.insert("dns-data".into(), d(v4.clone())); } x.insert("ignore-auto-dns".into(), d(!v4.is_empty())); })?;
    let bos = Ayarlar::new(); if hat::cagir(NM, aygit, &format!("{NM}.Device"), "Reapply", &(&bos, 0u64, 0u32)).is_err() { ac(kayit, aygit, None)?; } Ok(())
}
/// Telefonun kamerayla okuyacağı karekod metni
pub fn kare_metni(ad: &str, parola: &str, gizli: bool) -> String { let k = |s: &str| s.chars().flat_map(|c| if "\\;,:\"".contains(c) { vec!['\\', c] } else { vec![c] }).collect::<String>(); format!("WIFI:T:{};S:{};{}{};", if parola.is_empty() { "nopass" } else { "WPA" }, k(ad), if parola.is_empty() { String::new() } else { format!("P:{};", k(parola)) }, if gizli { "H:true;" } else { "" }) }
pub fn kare(m: &str) -> Result<Vec<String>, String> { let q = qrcodegen::QrCode::encode_text(m, qrcodegen::QrCodeEcc::Medium).map_err(|_| "Karekod çok uzun.")?; Ok((0..q.size()).map(|y| (0..q.size()).map(|x| if q.get_module(x, y) { '1' } else { '0' }).collect()).collect()) }
pub fn paylas(kayit: &str) -> Result<Value, String> {
    let a = hat::cagir(NM, kayit, BAG, "GetSettings", &()).map_err(izin)?; let ad = metin(&a["802-11-wireless"]["ssid"]); let g = &a["802-11-wireless-security"]; let mut p = String::new();
    if !g.is_null() { let v = hat::cagir(NM, kayit, BAG, "GetSecrets", &("802-11-wireless-security",)).map_err(izin)?; p = s(&v["802-11-wireless-security"]["psk"]).into(); if p.is_empty() { return Err(if s(&g["key-mgmt"]).contains("eap") { "Kurumsal ağ karekodla paylaşılamaz." } else { "Parola okunamadı." }.into()); } }
    Ok(json!({ "ad": ad, "parola": p, "kare": kare(&kare_metni(&ad, &p, a["802-11-wireless"]["hidden"] == true))? }))
}
#[cfg(test)] mod t {
    use super::*;
    #[test] fn guvenlikler() { for (a, b) in [((0, 0, 0), "acik"), ((1, 0, 0), "wep"), ((1, 0, 0x188), "parola"), ((1, 0, 0x588), "parola"), ((1, 0, 0x488), "wpa3"), ((1, 0, 0x288), "kurumsal"), ((0, 0, 0x800), "acik")] { assert_eq!(guvenlik(a.0, a.1, a.2), b); } }
    #[test] fn kare_kacis() { assert_eq!(kare_metni("Ev;1", "a:b\\c\"", false), "WIFI:T:WPA;S:Ev\\;1;P:a\\:b\\\\c\\\";;"); assert_eq!(kare_metni("Kafe", "", true), "WIFI:T:nopass;S:Kafe;H:true;;"); assert_eq!(kare("WIFI:;").unwrap().len(), 21); }
    #[test] fn ayni_ad_tek_satir() {
        let w = format!("{NM}.Device.Wireless"); let p = |g: u64, f: u64| json!({ format!("{NM}.AccessPoint"): { "Ssid": [69, 118], "Strength": g, "Flags": 1, "WpaFlags": 0, "RsnFlags": 0x188, "Frequency": f } });
        let o = json!({ KOK: { NM: { "WirelessEnabled": true } }, "/x/Devices/1": { format!("{NM}.Device"): { "DeviceType": 2, "State": 100, "Interface": "wlan0" }, w: { "AccessPoints": ["/a/1", "/a/2", "/a/3"], "ActiveAccessPoint": "/a/2" } }, "/a/1": p(90, 2412), "/a/2": p(40, 5180), "/a/3": p(99, 2412) });
        let k = json!({ "/k/1": { "connection": { "type": "802-11-wireless", "id": "Ev", "timestamp": 5 }, "802-11-wireless": { "ssid": [69, 118] }, "802-11-wireless-security": {} } });
        let v = kur(o.as_object().unwrap(), k.as_object().unwrap()); assert_eq!(v["aglar"].as_array().unwrap().len(), 1); assert_eq!((&v["aglar"][0]["yol"], &v["aglar"][0]["bagli"], &v["aglar"][0]["kayit"], &v["aglar"][0]["bant"]), (&json!("/a/2"), &json!(true), &json!("/k/1"), &json!("5 GHz")));
    }
    #[test] fn bos_sistem() { let v = kur(&Map::new(), &Map::new()); assert!(v["wifi"].is_null() && v["kablo"].as_array().unwrap().is_empty()); }
    #[test] fn parola_boyu() { assert!(parola_uygun("1234567").is_err() && parola_uygun("12345678").is_ok() && parola_uygun(&"a".repeat(64)).is_ok() && parola_uygun(&"z".repeat(64)).is_err()); }
}

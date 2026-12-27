//! Arka plan: Tailscale kopunca, izlenen cihaz çevrimdışı olunca ya da dosya gelince haber verir. Kapalı ayarların hiçbir işi yapılmaz.
use beacon_cekirdek::{ayar, ts};
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, process::Command, thread, time::{Duration, Instant}};
fn s(v: &Value) -> &str { v.as_str().unwrap_or_default() }
/// Eylem seçilirse `f` çalışır.
fn haber(baslik: String, metin: String, eylem: Option<(&'static str, fn())>) {
    thread::spawn(move || { let mut k = Command::new("notify-send"); k.args(["-a", "Beacon", "-i", "beacon", "-h", "string:desktop-entry:io.github.oktayyavuz.beacon"]); if let Some((ad, _)) = eylem { k.args(["-A", &format!("e={ad}")]); } k.args(["--", &baslik, &metin]); if let Ok(o) = k.output() && String::from_utf8_lossy(&o.stdout).trim() == "e" && let Some((_, f)) = eylem { f(); } });
}
fn yeniden() { if let Err(h) = ts::ac(true) { haber("Tailscale açılamadı".into(), h, None); } }
#[derive(Default)]
pub struct Bekci { kopuk: Option<Instant>, soylendi: bool, acikti: bool, cihaz: HashMap<String, (Option<Instant>, bool)>, anahtar: HashSet<String> }
/// Bir okumadan çıkan haberler: (başlık, metin, yeniden açma düğmesi)
impl Bekci {
    pub fn bak(&mut self, v: &Value, a: &ayar::Ayar, bilerek: bool, bekleme: Duration, simdi: i64) -> Vec<(String, String, bool)> {
        let mut l = vec![]; let calisiyor = v["durum"] == "acik" && v["ben"]["acik"] != false;
        if calisiyor { if self.soylendi { l.push(("Tailscale yeniden bağlandı".into(), String::new(), false)); } (self.kopuk, self.soylendi, self.acikti) = (None, false, true); }
        else if a.ts_kopma && self.acikti && !bilerek && !self.soylendi {
            // Uyku dönüşündeki ve modem değişimindeki kısa kopmalar haber değildir.
            if self.kopuk.get_or_insert_with(Instant::now).elapsed() >= bekleme { self.soylendi = true; let (m, d) = match s(&v["durum"]) { "kapali" => ("Kapatılmış.", true), "giris" => ("Yeniden giriş istiyor.", false), "yok" => ("Tailscale hizmeti çalışmıyor.", false), _ => ("Sunucusuna ulaşamıyor.", true) }; l.push(("Tailscale bağlantısı koptu".into(), m.into(), d)); }
        }
        if !calisiyor { self.cihaz.clear(); return l; }
        for c in v["cihazlar"].as_array().into_iter().flatten().filter(|c| a.izlenen.iter().any(|i| i == s(&c["id"]))) {
            let k = self.cihaz.entry(s(&c["id"]).into()).or_default(); let ad = s(&c["ad"]);
            if c["acik"] == true { if k.1 { l.push((format!("{ad} yeniden çevrimiçi"), String::new(), false)); } *k = (None, false); } else if !k.1 && k.0.get_or_insert_with(Instant::now).elapsed() >= bekleme { k.1 = true; l.push((format!("{ad} çevrimdışı"), "Tailscale'de görünmüyor. Kapanmış ya da interneti kesilmiş olabilir.".into(), false)); }
        }
        for c in v["cihazlar"].as_array().into_iter().flatten().filter(|c| a.izlenen.iter().any(|i| i == s(&c["id"]))).chain([&v["ben"]]) { let b = c["biter"].as_i64().unwrap_or(0); let g = (b - simdi) / 86400; if b > simdi && g < 7 && self.anahtar.insert(s(&c["id"]).into()) { l.push((format!("{} için Tailscale anahtarı bitiyor", s(&c["ad"])), format!("{} sonra bağlantı kesilir. O cihazda yeniden giriş yap.", if g < 1 { "Bir gün içinde".to_string() } else { format!("{g} gün") }).replace("Bir gün içinde sonra", "Bir gün içinde"), false)); } }
        l
    }
}
pub fn calis() -> ! {
    let mut b = Bekci::default(); let sn = |a: &str, v: u64| std::env::var(a).ok().and_then(|x| x.parse().ok()).unwrap_or(v); let (ara, bekleme) = (sn("BEACON_ARA", 15), sn("BEACON_BEKLE", 30));
    loop {
        let a = ayar::oku();
        if a.ts_kopma || a.ts_al || !a.izlenen.is_empty() {
            let v = ts::hafif(); if v["var"] != false { let simdi = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs() as i64); for (x, y, d) in b.bak(&v, &a, ts::bilerek(), Duration::from_secs(bekleme), simdi) { haber(x, y, d.then_some(("Yeniden bağlan", yeniden))); } }
            if a.ts_al && v["durum"] == "acik" { let n = ts::gelen(); if n > 0 { let k = ayar::indirilen(); match ts::al(&k) { Ok(()) => haber(if n == 1 { "Tailscale'den dosya geldi".into() } else { format!("Tailscale'den {n} dosya geldi") }, format!("{} klasörüne kondu.", k.file_name().unwrap_or_default().to_string_lossy()), Some(("Klasörü aç", || { let _ = Command::new("xdg-open").arg(ayar::indirilen()).status(); }))), Err(h) => eprintln!("dosya alınamadı: {h}") } } }
        }
        thread::sleep(Duration::from_secs(ara));
    }
}
#[cfg(test)] mod t {
    use super::*; use serde_json::json;
    fn v(d: &str, ben: bool, c: bool) -> Value { json!({ "durum": d, "ben": { "id": "0", "ad": "pc", "acik": ben }, "cihazlar": [{ "id": "1", "ad": "sunucu", "acik": c, "biter": 0 }, { "id": "2", "ad": "başka", "acik": false }] }) }
    #[test] fn haberler() {
        let a = ayar::Ayar { izlenen: vec!["1".into()], ..Default::default() }; let z = Duration::ZERO; let mut b = Bekci::default();
        assert!(b.bak(&v("kapali", false, false), &a, false, z, 0).is_empty(), "baştan kapalıysa haber yok"); assert!(b.bak(&v("acik", true, true), &a, false, z, 0).is_empty());
        let l = b.bak(&v("acik", true, false), &a, false, z, 0); assert_eq!(l.len(), 1); assert!(l[0].0.contains("sunucu çevrimdışı")); assert!(b.bak(&v("acik", true, false), &a, false, z, 0).is_empty(), "bir kez söylenir"); assert_eq!(b.bak(&v("acik", true, true), &a, false, z, 0)[0].0, "sunucu yeniden çevrimiçi");
        assert!(b.bak(&v("kapali", false, false), &a, true, z, 0).is_empty(), "bilerek kapatma"); let l = b.bak(&v("kapali", false, false), &a, false, z, 0); assert!(l[0].2); assert_eq!(b.bak(&v("acik", true, true), &a, false, z, 0)[0].0, "Tailscale yeniden bağlandı");
        assert!(b.bak(&v("aciliyor", false, true), &a, false, Duration::from_secs(60), 0).is_empty(), "kısa kopma");
    }
    #[test] fn anahtar() { let mut x = v("acik", true, true); x["cihazlar"][0]["biter"] = json!(3 * 86400 + 5); let a = ayar::Ayar { izlenen: vec!["1".into()], ..Default::default() }; let mut b = Bekci::default(); let l = b.bak(&x, &a, false, Duration::ZERO, 1); assert_eq!(l.len(), 1); assert!(l[0].1.starts_with("3 gün sonra")); assert!(b.bak(&x, &a, false, Duration::ZERO, 1).is_empty()); }
}

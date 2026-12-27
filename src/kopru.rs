//! Arayüzün köprüsü. Her istek kendi iş parçacığında çalışır, pencere beklemez.
use crate::{hizmet, kapi};
use beacon_cekirdek::{ag, ayar, bt, hat, teshis, trafik, ts};
use core::pin::Pin;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use std::{process::Command, sync::{LazyLock, Mutex, atomic::{AtomicBool, Ordering::Relaxed}}, thread, time::Duration};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("ek.h");
        fn ek_one(jeton: &QString);
    }
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type Arka = super::ArkaRust;
        #[qsignal]
        fn cevap(self: Pin<&mut Arka>, no: i32, veri: QString);
        /// Teşhis adımları, eşleştirme soruları, değişen bölümler
        #[qsignal]
        fn olay(self: Pin<&mut Arka>, tur: QString, veri: QString);
        #[qinvokable]
        fn iste(self: Pin<&mut Arka>, no: i32, istek: &QString);
        #[qinvokable]
        fn basla(self: Pin<&mut Arka>);
        #[qinvokable]
        fn bolum(self: &Arka) -> QString;
    }
    impl cxx_qt::Threading for Arka {}
}
#[derive(Default)]
pub struct ArkaRust;
static OLCER: LazyLock<Mutex<trafik::Olcer>> = LazyLock::new(Default::default);
pub fn olc() -> Value { OLCER.lock().unwrap().oku() }
fn bekci_acik() -> bool { Command::new("systemctl").args(["--user", "is-enabled", "-q", "beacon.service"]).status().is_ok_and(|s| s.success()) }
/// Haber isteyen ayar varsa bekçi açık olur, yoksa kapanır.
fn bekci_ayarla(a: &ayar::Ayar) { let ister = a.ts_kopma || a.ts_al || !a.izlenen.is_empty(); if ister != bekci_acik() { let _ = Command::new("systemctl").args(["--user", if ister { "enable" } else { "disable" }, "--now", "-q", "beacon.service"]).status(); } }
fn yap(i: &Value, olay: &(dyn Fn(&str, Value) + Sync)) -> Result<Value, String> {
    let s = |k: &str| i[k].as_str().unwrap_or_default(); let b = |k: &str| i[k] == json!(true); let bos = |r: Result<(), String>| r.map(|_| json!({}));
    match s("k") {
        "trafik" => Ok(olc()), "gunler" => OLCER.lock().unwrap().gunler(), "kural" => bos(trafik::kural(s("a"), b("durdur"), i["inen"].as_u64().unwrap_or(0) as u32, i["cikan"].as_u64().unwrap_or(0) as u32)), "gecmis-sil" => bos(trafik::gecmis_sil()),
        "hizmet-kur" => bos(hizmet::kur()), "hizmet-kaldir" => bos(hizmet::kaldir()),
        "ag" => ag::oku(), "wifi" => bos(ag::wifi_ac(b("acik"))), "wifi-tara" => bos(ag::tara(s("aygit"))), "ag-ac" => bos(ag::ac(s("kayit"), s("aygit"), i["parola"].as_str())), "ag-baglan" => bos(ag::baglan(s("aygit"), s("nokta"), s("ad"), s("guvenlik"), s("parola"), b("gizli"))), "ag-vazgec" => { ag::vazgec(); Ok(json!({})) }
        "ag-kes" => bos(ag::kes(s("etkin"))), "ag-birak" => bos(ag::birak(s("aygit"))), "ag-unut" => bos(ag::unut(s("kayit"))), "ag-kendi" => bos(ag::kendi(s("kayit"), b("acik"))), "paylas" => ag::paylas(s("kayit")),
        "dns" => { let l: Vec<String> = i["l"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect(); bos(ag::dns(s("kayit"), s("aygit"), &l)) }
        "bt" => bt::oku(), "bt-guc" => bos(bt::guc(s("yol"), b("acik"))), "bt-tara" => bos(bt::tara(s("yol"), b("acik"))), "bt-bagla" => bos(bt::baglan(s("a"))), "bt-kes" => bos(bt::kes(s("a"))), "bt-yenile" => bos(bt::yenile(s("a"))), "bt-unut" => bos(bt::unut(s("yol"), s("a"))), "bt-ses" => bos(bt::ses(s("kart"), s("profil"))),
        "bt-esles" => bos(bt::eslestir(s("yol"), s("a"))), "bt-cevap" => { bt::cevapla(i["c"].as_str().map(Into::into)); Ok(json!({})) } "bt-vazgec" => { bt::eslesme_vazgec(s("a")); Ok(json!({})) }
        "ts" => { let mut v = ts::oku(); let a = ayar::oku(); for c in v["cihazlar"].as_array_mut().into_iter().flatten() { let z = a.izlenen.iter().any(|x| c["id"] == json!(x)); c["izlenen"] = json!(z); } v["ayar"] = json!(a); Ok(v) }
        "ts-ac" => bos(ts::ac(b("acik"))), "ts-cikis" => bos(ts::cikis(s("ip"))), "ts-gonder" => { let l: Vec<String> = i["l"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect(); bos(ts::gonder(&l, s("ip"))) } "ts-vazgec" => { ts::vazgec(); Ok(json!({})) }
        "ts-al" => { let k = ayar::indirilen(); ts::al(&k)?; Ok(json!({ "klasor": k })) }
        "ts-ayar" => { let mut a = ayar::oku(); match s("ne") { "kopma" => a.ts_kopma = b("v"), "al" => a.ts_al = b("v"), _ => { a.izlenen.retain(|x| x != s("id")); if b("v") { a.izlenen.push(s("id").into()); } } } ayar::yaz(&a)?; bekci_ayarla(&a); Ok(json!(a)) }
        "teshis" => { let a = ag::oku().unwrap_or_default(); Ok(teshis::bak(&a, olc, |v| olay("adim", v))) }
        "ac" => { let u = s("adres"); if !(u.starts_with("http://") || u.starts_with("https://") || std::path::Path::new(u).is_dir()) { return Err("Bu adres açılamaz.".into()); } let _ = Command::new("xdg-open").arg(u).spawn().map(|mut c| thread::spawn(move || c.wait())); Ok(json!({})) }
        "ayarlar" => { let m = if s("ne") == "bt" { "kcm_bluetooth" } else { "kcm_networkmanagement" }; Command::new("systemsettings").arg(m).spawn().map(|mut c| { thread::spawn(move || c.wait()); json!({}) }).map_err(|_| "Sistem Ayarları açılamadı.".into()) }
        k => Err(format!("Bilinmeyen istek: {k}")),
    }
}
impl ffi::Arka {
    fn iste(self: Pin<&mut Self>, no: i32, istek: &QString) {
        let i: Value = serde_json::from_str(&istek.to_string()).unwrap_or_default(); let q = self.qt_thread();
        thread::spawn(move || {
            let q2 = q.clone(); let q2 = Mutex::new(q2); let o = move |t: &str, v: Value| { let (t, v) = (t.to_string(), v.to_string()); let _ = q2.lock().unwrap().queue(move |a| a.olay(QString::from(&t), QString::from(&v))); };
            let v = yap(&i, &o).unwrap_or_else(|h| json!({ "hata": h })).to_string(); let _ = q.queue(move |a| a.cevap(no, QString::from(&v)));
        });
    }
    fn basla(self: Pin<&mut Self>) {
        static KIRLI: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
        let q = self.qt_thread(); let k = Mutex::new(self.qt_thread()); bt::soran(move |v| { let v = v.to_string(); let _ = k.lock().unwrap().queue(move |a| a.olay("es".into(), QString::from(&v))); });
        let k = self.qt_thread(); kapi::dinle(move |j, b| { let _ = k.queue(move |a| { ffi::ek_one(&QString::from(&j)); a.olay("one".into(), QString::from(&json!({ "bolum": b }).to_string())) }); });
        // Değişiklikler sık gelir; saniyenin üçte birinde toplanıp bir kez söylenir.
        thread::spawn(|| loop { let _ = hat::dinle(|n| KIRLI[usize::from(n == "bt")].store(true, Relaxed)); thread::sleep(Duration::from_secs(5)); });
        thread::spawn(move || loop { thread::sleep(Duration::from_millis(330)); for (i, n) in ["ag", "bt"].into_iter().enumerate() { if KIRLI[i].swap(false, Relaxed) && q.queue(move |a| a.olay("degisti".into(), QString::from(&json!(n).to_string()))).is_err() { return; } } });
        let a = ayar::oku(); thread::spawn(move || bekci_ayarla(&a));
    }
    fn bolum(&self) -> QString { QString::from(crate::BOLUM.get().map_or("", |s| s)) }
}

//! Beacon: ağ paneli.
mod bekci;
mod hizmet;
mod kapi;
mod kopru;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::{env, process::ExitCode, sync::OnceLock};

pub const KIMLIK: &str = "io.github.oktayyavuz.beacon";
pub static BOLUM: OnceLock<String> = OnceLock::new();
const BOLUMLER: [&str; 5] = ["programlar", "aglar", "bluetooth", "tailscale", "teshis"];
fn sonuc(r: Result<(), String>, m: &str) -> ExitCode { match r { Ok(()) => { println!("{m}"); ExitCode::SUCCESS } Err(h) => { eprintln!("beacon: {h}"); ExitCode::FAILURE } } }
fn main() -> ExitCode {
    let a: Vec<String> = env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--surum" | "--version"] => { println!("beacon {}", env!("CARGO_PKG_VERSION")); return ExitCode::SUCCESS }
        ["-h" | "--yardim" | "--help"] => { println!("Beacon: ağ paneli\n\n  beacon [bölüm]        pencereyi aç ({})\n  beacon neden          internet niye yavaş, uçbirimde bak\n  beacon hizmet kur     günlük toplam ve sınırlama için sayaç hizmetini kur\n  beacon hizmet kaldir  hizmeti ve saydıklarını sil", BOLUMLER.join(", ")); return ExitCode::SUCCESS }
        ["bekci"] => bekci::calis(),
        ["neden"] => { let g = beacon_cekirdek::ag::oku().unwrap_or_default(); let v = beacon_cekirdek::teshis::bak(&g, kopru::olc, |v| if v["durum"] != "bakiyor" { let i = match v["durum"].as_str() { Some("tamam") => "✓", Some("sorun") => "✗", _ => "!" }; println!("{i} {:<14} {}", v["ad"].as_str().unwrap_or(""), v["metin"].as_str().unwrap_or("")) }); println!("\n{}\n{}", v["baslik"].as_str().unwrap_or(""), v["metin"].as_str().unwrap_or("")); return if v["iyi"] == true { ExitCode::SUCCESS } else { ExitCode::from(3) } }
        ["hizmet", "kur"] => return sonuc(hizmet::kur(), "Sayaç hizmeti çalışıyor."), ["hizmet", "kaldir"] => return sonuc(hizmet::kaldir(), "Sayaç hizmeti kaldırıldı."),
        [] => {} [b] if BOLUMLER.contains(&b) => { let _ = BOLUM.set(b.into()); }
        _ => { eprintln!("Bilinmeyen komut. Yardım: beacon --yardim"); return ExitCode::FAILURE }
    }
    if kapi::cagir(&env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default(), BOLUM.get().map_or("", |s| s)) { return ExitCode::SUCCESS; }
    // Dosya seçme penceresi masaüstünün kendisinden (portal) gelsin. Başlatılan programlara geçmesin diye hemen silinir.
    unsafe { std::env::set_var("QT_QPA_PLATFORMTHEME", "xdgdesktopportal"); }
    let mut app = QGuiApplication::new();
    unsafe { std::env::remove_var("QT_QPA_PLATFORMTHEME"); }
    QGuiApplication::set_desktop_file_name(&QString::from(KIMLIK)); if let Some(a) = app.as_mut() { a.set_application_name(&QString::from("Beacon")); }
    let mut m = QQmlApplicationEngine::new(); if let Some(m) = m.as_mut() { m.load(&QUrl::from("qrc:/qt/qml/beacon/arayuz/Ana.qml")); }
    let k = app.as_mut().map_or(1, |a| a.exec()); kapi::birak(); std::process::exit(k);
}

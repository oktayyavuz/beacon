//! Yalnız okur: dene ag | bt | ts | trafik | teshis
fn main() {
    let a = std::env::args().nth(1).unwrap_or_default(); let y = |v: Result<serde_json::Value, String>| println!("{}", serde_json::to_string_pretty(&v.unwrap_or_else(|h| h.into())).unwrap());
    let mut o = beacon_cekirdek::trafik::Olcer::default();
    match a.as_str() { "ag" => y(beacon_cekirdek::ag::oku()), "bt" => y(beacon_cekirdek::bt::oku()), "ts" => y(Ok(beacon_cekirdek::ts::oku())), "trafik" => { o.oku(); std::thread::sleep(std::time::Duration::from_secs(2)); y(Ok(o.oku())) }
        _ => { let ag = beacon_cekirdek::ag::oku().unwrap_or_default(); let o = std::sync::Mutex::new(o); let s = beacon_cekirdek::teshis::bak(&ag, || o.lock().unwrap().oku(), |v| if v["durum"] != "bakiyor" { println!("{:<14} {:<7} {}", v["ad"].as_str().unwrap(), v["durum"].as_str().unwrap(), v["metin"].as_str().unwrap()) }); println!("=> {}\n   {}\n   {}", s["baslik"].as_str().unwrap(), s["metin"].as_str().unwrap(), s["eylem"]); } }
}

//! nftables tarafı. Kullanıcının seçebildiği hiçbir ad nft'ye verilmez: cgroup'lar numarasıyla, hızlar sayıyla yazılır.
use serde_json::Value;
use std::{collections::HashMap, io::{Read, Write}, process::{Command, Stdio}};

/// Yerel adresler internet sayılmaz. Tailscale'in iç adresleri (100.64/10) de buradadır; onun trafiği dışarı tailscaled adına çıkar.
const YEREL4: &str = "10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16, 224.0.0.0/3";
const YEREL6: &str = "::1/128, fc00::/7, fe80::/10, ff00::/8";
pub fn tablo() -> String {
    let kume = |a: &str, s: u8| format!("set {a} {{ typeof socket cgroupv2 level {s}; size 8192; flags dynamic,timeout; timeout 1d; counter; }}\n");
    let zincir = |a: &str, kanca: &str, yon: &str, ad: &str, arayuz: &str| format!("chain {a} {{ type filter hook {kanca} priority -5; policy accept;\n{arayuz} \"lo\" return\njump kural_{a}\nip {yon} {{ {YEREL4} }} return\nip6 {yon} {{ {YEREL6} }} return\ncounter name toplam_{a}\nupdate @p_{ad} {{ socket cgroupv2 level 5 }}\nupdate @s_{ad} {{ socket cgroupv2 level 2 }}\n}}\n");
    format!("table inet beacon\ndelete table inet beacon\ntable inet beacon {{\ncounter toplam_gelen {{ }}\ncounter toplam_giden {{ }}\ncounter kap_gelen {{ }}\ncounter kap_giden {{ }}\n{}{}{}{}chain kural_gelen {{ }}\nchain kural_giden {{ }}\n{}{}chain kap {{ type filter hook forward priority -5; policy accept;\nip saddr != {{ {YEREL4} }} ip daddr {{ {YEREL4} }} counter name kap_gelen\nip daddr != {{ {YEREL4} }} ip saddr {{ {YEREL4} }} counter name kap_giden\n}}\n}}\n",
        kume("p_gelen", 5), kume("p_giden", 5), kume("s_gelen", 2), kume("s_giden", 2), zincir("gelen", "input", "saddr", "gelen", "iifname"), zincir("giden", "output", "daddr", "giden", "oifname"))
}
/// Bir programın kuralı: cgroup numaraları, durdurma ya da KB/sn sınırı
#[derive(Clone, Debug, PartialEq)]
pub struct Kural { pub no: Vec<u64>, pub durdur: bool, pub inen: u32, pub cikan: u32 }
pub fn kurallar(l: &[Kural]) -> String {
    let mut s = String::from("flush chain inet beacon kural_gelen\nflush chain inet beacon kural_giden\n");
    for k in l.iter().filter(|k| !k.no.is_empty()) {
        let n = k.no.iter().map(u64::to_string).collect::<Vec<_>>().join(", ");
        if k.durdur { s += &format!("add rule inet beacon kural_gelen socket cgroupv2 level 5 {{ {n} }} drop\nadd rule inet beacon kural_giden socket cgroupv2 level 5 {{ {n} }} reject\n"); continue; }
        for (z, h) in [("gelen", k.inen), ("giden", k.cikan)] { if h > 0 { s += &format!("add rule inet beacon kural_{z} socket cgroupv2 level 5 {{ {n} }} limit rate over {h} kbytes/second burst {} kbytes drop\n", (h / 5).max(64)); } }
    }
    s
}
pub fn calistir(k: &[&str], girdi: &str) -> Result<String, String> {
    let mut c = Command::new("/usr/bin/nft").args(k).env_clear().stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|h| format!("nft açılamadı: {h}"))?;
    if let Some(mut g) = c.stdin.take() { let _ = g.write_all(girdi.as_bytes()); }
    let mut hata = c.stderr.take(); let mut s = String::new(); if let Some(mut o) = c.stdout.take() { let _ = o.read_to_string(&mut s); }
    let d = c.wait().map_err(|h| h.to_string())?; if d.success() { return Ok(s); }
    let mut e = String::new(); if let Some(h) = hata.as_mut() { let _ = h.read_to_string(&mut e); } Err(e.lines().next().unwrap_or("nft hata verdi").to_string())
}
#[derive(Default, Debug)]
pub struct Okuma { pub kume: HashMap<(String, u64), u64>, pub sayac: HashMap<String, u64> }
/// `nft -j list table` çıktısı; yalnız çekirdekten doğrudan okunamazsa kullanılır (`sayac`). Kümede cgroup yolu, silinmişse numarası durur: `no` yolu numaraya çevirir.
pub fn coz(s: &str, no: impl Fn(&str) -> Option<u64>) -> Option<Okuma> {
    let v: Value = serde_json::from_str(s).ok()?; let mut o = Okuma::default();
    for x in v["nftables"].as_array()? {
        if let Some(c) = x.get("counter") { o.sayac.insert(c["name"].as_str()?.into(), c["bytes"].as_u64()?); }
        if let Some(k) = x.get("set") { for e in k["elem"].as_array().into_iter().flatten() { let e = &e["elem"]; let Some(a) = (match &e["val"] { Value::String(s) => no(s), v => v.as_u64() }) else { continue }; o.kume.insert((k["name"].as_str()?.into(), a), e["counter"]["bytes"].as_u64().unwrap_or(0)); } }
    }
    Some(o)
}
#[cfg(test)] mod t {
    use super::*;
    #[test] fn kural_metni() {
        let s = kurallar(&[Kural { no: vec![5, 6], durdur: true, inen: 0, cikan: 0 }, Kural { no: vec![7], durdur: false, inen: 500, cikan: 0 }, Kural { no: vec![], durdur: true, inen: 0, cikan: 0 }]);
        assert_eq!(s.lines().count(), 5); assert!(s.contains("{ 5, 6 } drop") && s.contains("{ 7 } limit rate over 500 kbytes/second burst 100 kbytes drop"));
    }
    #[test] fn cikti() { let o = coz(r#"{"nftables":[{"metainfo":{}},{"counter":{"name":"toplam_gelen","bytes":9}},{"set":{"name":"p_gelen","elem":[{"elem":{"val":42,"counter":{"packets":1,"bytes":7}}},{"elem":{"val":"a/b","counter":{"bytes":3}}}]}}]}"#, |y| (y == "a/b").then_some(5)).unwrap(); assert_eq!((o.sayac["toplam_gelen"], o.kume[&("p_gelen".into(), 42)], o.kume[&("p_gelen".into(), 5)]), (9, 7, 3)); assert!(coz("bozuk", |_| None).is_none()); }
}

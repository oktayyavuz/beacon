//! Hangi program interneti kullanıyor? Sistem hizmeti kuruluysa her şeyi sayar; değilse yalnız kendi programlarının açık TCP bağlantılarından ölçülür.
use beacon_hizmet::{SOKET, birim};
use serde_json::{Value, json};
use std::{collections::{BTreeMap, HashMap}, fs, io::{BufRead, BufReader, Write}, net::IpAddr, os::unix::net::UnixStream, path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};

pub fn sor(i: &Value) -> Result<Value, String> {
    let y = std::env::var_os("BEACON_SOKET").map(PathBuf::from).unwrap_or_else(|| SOKET.into()); let mut s = UnixStream::connect(y).map_err(|_| "Sayaç hizmeti çalışmıyor.".to_string())?; let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
    writeln!(s, "{i}").map_err(|h| h.to_string())?; let mut l = String::new(); BufReader::new(s).read_line(&mut l).map_err(|_| "Sayaç hizmeti yanıt vermedi.")?; let v: Value = serde_json::from_str(&l).map_err(|_| "Sayaç hizmeti yanıt vermedi.")?;
    match v["hata"].as_str() { Some(h) => Err(h.into()), None => Ok(v) }
}
fn yerel(a: &IpAddr) -> bool { match a { IpAddr::V4(a) => a.is_private() || a.is_loopback() || a.is_link_local() || a.octets()[0] >= 224 || (a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64), IpAddr::V6(a) => a.to_ipv4_mapped().map_or(a.is_loopback() || a.segments()[0] & 0xfe00 == 0xfc00 || a.segments()[0] & 0xffc0 == 0xfe80, |m| yerel(&IpAddr::V4(m))) } }
/// `ss -tinpHO` satırı: (bağlantı, süreç, inen, çıkan)
fn satir(l: &str) -> Option<(String, i32, u64, u64)> {
    let p: Vec<&str> = l.split_whitespace().collect(); let (b, u) = (p.get(3)?, p.get(4)?); let a: IpAddr = u.rsplit_once(':')?.0.trim_matches(['[', ']']).split('%').next()?.parse().ok()?; if yerel(&a) { return None; }
    let al = |k: &str| p.iter().find_map(|x| x.strip_prefix(k)).and_then(|x| x.parse().ok()).unwrap_or(0u64); let pid = l.split("pid=").nth(1)?.split(',').next()?.parse().ok()?; Some((format!("{b} {u}"), pid, al("bytes_received:"), al("bytes_acked:")))
}
fn surec(pid: i32) -> Option<String> {
    let y = fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?; let y = y.trim().strip_prefix("0::")?;
    birim::yol(y).filter(|x| x.0.is_some()).map(|x| x.1).or_else(|| fs::read_to_string(format!("/proc/{pid}/comm")).ok().map(|s| s.trim().to_string()))
}
/// Program adı ve simgesi
pub struct Adlar { klasorler: Vec<PathBuf>, bilinen: HashMap<String, (String, String)> }
impl Default for Adlar { fn default() -> Self { let v = crate::ayar::veri(); let mut l = vec![v.join("applications"), v.join("flatpak/exports/share/applications")]; l.extend(std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share:/var/lib/flatpak/exports/share".into()).split(':').map(|d| Path::new(d).join("applications"))); l.push("/etc/xdg/autostart".into()); l.push(crate::ayar::klasor().join("autostart")); Adlar { klasorler: l, bilinen: HashMap::new() } } }
impl Adlar {
    fn dosya(&self, a: &str) -> Option<(String, String)> {
        let s = self.klasorler.iter().find_map(|k| fs::read_to_string(k.join(format!("{a}.desktop"))).ok())?; let (mut ad, mut tr, mut simge, mut ic) = (String::new(), String::new(), String::new(), false);
        for l in s.lines() { if l.starts_with('[') { ic = l == "[Desktop Entry]"; continue; } if !ic { continue; } if let Some(v) = l.strip_prefix("Name=") { ad = v.into(); } else if let Some(v) = l.strip_prefix("Name[tr]=") { tr = v.into(); } else if let Some(v) = l.strip_prefix("Icon=") { simge = v.into(); } }
        let ad = if tr.is_empty() { ad } else { tr }; (!ad.is_empty()).then_some((ad, simge))
    }
    /// Sistem hizmetlerinin anahtarı `/` ile başlar.
    pub fn bul(&mut self, a: &str) -> (String, String) {
        if let Some(x) = self.bilinen.get(a) { return x.clone(); }
        let guzel = |a: &str| { let s = a.rsplit('.').next().filter(|x| x.len() > 1).unwrap_or(a).replace(['-', '_'], " "); let mut c = s.chars(); c.next().map_or(String::new(), |b| b.to_uppercase().collect::<String>() + c.as_str()) };
        let x = match a.strip_prefix('/') {
            Some(h) => { let (ad, simge) = match h { "tailscaled" => ("Tailscale", "network-vpn"), "systemd-resolved" => ("DNS sorguları", "network-server"), "systemd-timesyncd" | "chronyd" | "ntpd" => ("Saat eşitleme", "clock"), "NetworkManager" => ("Ağ denetimi", "network-wired"), "kap" => ("Docker ve sanal makineler", "docker"), "docker" => ("Docker", "docker"), "packagekit" | "pacman" => ("Sistem güncellemesi", "system-software-update"), "sshd" => ("SSH", "utilities-terminal"), _ => ("", "") }; if ad.is_empty() { (guzel(h), "system-run".into()) } else { (ad.into(), simge.into()) } }
            None if a == "tmux" || a == "run" => (if a == "tmux" { "Terminal (tmux)" } else { "Terminal komutu" }.into(), "utilities-terminal".into()),
            None => self.dosya(a).unwrap_or_else(|| (guzel(a), String::new())),
        };
        self.bilinen.insert(a.into(), x.clone()); x
    }
}
#[derive(Default)]
pub struct Olcer { adlar: Adlar, once: Option<(Instant, BTreeMap<String, [u64; 2]>, [u64; 2], bool)>, bag: HashMap<String, [u64; 2]>, birik: BTreeMap<String, [u64; 2]>, hat0: Option<[u64; 2]>, son: Value }
fn ikili(v: &Value) -> [u64; 2] { [v[0].as_u64().unwrap_or(0), v[1].as_u64().unwrap_or(0)] }
/// Varsayılan yolun geçtiği aygıt
pub fn cikis_aygiti() -> Option<String> { fs::read_to_string("/proc/net/route").ok()?.lines().skip(1).filter_map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); (p.get(1) == Some(&"00000000") && p.get(7) == Some(&"00000000")).then(|| (p[6].parse::<u32>().unwrap_or(0), p[0].to_string())) }).min().map(|x| x.1) }
fn hat_sayaci() -> Option<[u64; 2]> { let a = cikis_aygiti()?; let o = |d: &str| fs::read_to_string(format!("/sys/class/net/{a}/statistics/{d}")).ok()?.trim().parse().ok(); Some([o("rx_bytes")?, o("tx_bytes")?]) }
impl Olcer {
    fn soket(&mut self) {
        let Ok(o) = Command::new("ss").args(["-tinpHO"]).output() else { return }; let ilk = self.bag.is_empty() && self.birik.is_empty(); let mut yeni = HashMap::new();
        for (b, pid, i, c) in String::from_utf8_lossy(&o.stdout).lines().filter_map(satir) { let Some(a) = surec(pid) else { continue }; let on = self.bag.get(&b).copied().unwrap_or(if ilk { [i, c] } else { [0, 0] }); let t = self.birik.entry(a).or_default(); t[0] += i.saturating_sub(on[0]); t[1] += c.saturating_sub(on[1]); yeni.insert(b, [i, c]); } self.bag = yeni;
    }
    pub fn oku(&mut self) -> Value {
        if let Some(o) = &self.once && o.0.elapsed() < Duration::from_millis(300) && !self.son.is_null() { return self.son.clone(); }
        let h = sor(&json!({ "k": "durum" })); let var = h.is_ok(); let v = h.unwrap_or_default();
        let (simdi, genel): (BTreeMap<String, [u64; 2]>, [u64; 2]) = if var { (v["programlar"].as_object().into_iter().flatten().map(|(a, x)| (a.clone(), ikili(x))).collect(), ikili(&v["genel"])) } else { self.soket(); (self.birik.clone(), hat_sayaci().or(self.hat0).unwrap_or_default()) }; self.hat0 = Some(genel);
        let t = Instant::now(); let once = self.once.take().filter(|o| o.3 == var); let sure = once.as_ref().map_or(1.0, |o| t.duration_since(o.0).as_secs_f64()).max(0.05);
        let hiz = |x: [u64; 2], y: Option<[u64; 2]>| { let y = y.unwrap_or(x); [0, 1].map(|i| (x[i].saturating_sub(y[i]) as f64 / sure) as u64) };
        let mut hepsi: Vec<String> = simdi.keys().chain(v["bugun"].as_object().into_iter().flatten().map(|x| x.0)).chain(v["kurallar"].as_object().into_iter().flatten().map(|x| x.0)).filter(|a| a.as_str() != "/*").cloned().collect(); hepsi.sort(); hepsi.dedup();
        let mut l: Vec<Value> = hepsi.into_iter().map(|a| { let x = simdi.get(&a).copied().unwrap_or_default(); let y = once.as_ref().map(|o| o.1.get(&a).copied().unwrap_or_default()); let h = hiz(x, y.or(Some(x))); let (ad, simge) = self.adlar.bul(&a); json!({ "a": a, "ad": ad, "simge": simge, "sistem": a.starts_with('/'), "hiz": h, "bugun": if var { ikili(&v["bugun"][&a]) } else { x }, "kural": v["kurallar"][&a] }) }).filter(|p| !p["kural"].is_null() || ikili(&p["hiz"]) != [0, 0] || ikili(&p["bugun"]).iter().sum::<u64>() >= 1000).collect();
        let top = |v: &Value| { let i = ikili(v); i[0] + i[1] }; l.sort_by_key(|p| (p["kural"]["durdur"] != true, std::cmp::Reverse(top(&p["hiz"]) / 2000), std::cmp::Reverse(top(&p["bugun"])), p["a"].as_str().unwrap_or("").to_string()));
        let gh = hiz(genel, once.as_ref().map(|o| o.2)); let bugun = if var { ikili(&v["bugun"]["/*"]) } else { [0, 0] }; let ilk = once.is_none(); self.once = Some((t, simdi, genel, var));
        self.son = json!({ "hizmet": var, "eski": var && v["surum"] != env!("CARGO_PKG_VERSION"), "uyari": v["uyari"], "programlar": l, "hiz": gh, "bugun": bugun, "ilk": ilk }); self.son.clone()
    }
    /// Son günlerin toplamı ve her günün programları
    pub fn gunler(&mut self) -> Result<Value, String> {
        let v = sor(&json!({ "k": "gunler" }))?; let mut l = vec![];
        for (g, t) in v["gunler"].as_object().into_iter().flatten() { let mut p: Vec<Value> = t.as_object().into_iter().flatten().filter(|(a, _)| a.as_str() != "/*").map(|(a, x)| { let (ad, simge) = self.adlar.bul(a); json!({ "a": a, "ad": ad, "simge": simge, "b": x }) }).collect(); p.sort_by_key(|p| { let i = ikili(&p["b"]); std::cmp::Reverse(i[0] + i[1]) }); p.truncate(40); l.push(json!({ "gun": g, "toplam": ikili(&t["/*"]), "programlar": p })); }
        Ok(json!({ "gunler": l }))
    }
}
pub fn kural(a: &str, durdur: bool, inen: u32, cikan: u32) -> Result<(), String> { sor(&json!({ "k": "kural", "a": a, "durdur": durdur, "inen": inen, "cikan": cikan })).map(|_| ()) }
pub fn gecmis_sil() -> Result<(), String> { sor(&json!({ "k": "sil" })).map(|_| ()) }
#[cfg(test)] mod t {
    use super::*;
    #[test] fn ss_satiri() {
        let l = r#"ESTAB 0 0 192.168.8.2:43276 149.154.166.110:443 users:(("bun",pid=6020,fd=11)) bbr wscale:9,10 rto:232 bytes_sent:25104 bytes_acked:25105 bytes_received:36995 segs_out:92"#; assert_eq!(satir(l), Some(("192.168.8.2:43276 149.154.166.110:443".into(), 6020, 36995, 25105)));
        assert_eq!(satir(&l.replace("149.154.166.110", "192.168.1.5")), None); assert!(satir(&l.replace("149.154.166.110", "[2a00:1450::1]")).is_some()); assert_eq!(satir(&l.replace("149.154.166.110", "[::ffff:10.0.0.1]")), None); assert_eq!(satir("ESTAB 0 0"), None);
    }
    #[test] fn adlar() { let mut a = Adlar::default(); assert_eq!(a.bul("/tailscaled").0, "Tailscale"); assert_eq!(a.bul("com.ornek.yokBoyle").0, "YokBoyle"); }
}

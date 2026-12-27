//! Beacon'ın sistem hizmeti. Yalnız üç iş yapar: program başına internet trafiğini sayar, istenen programı durdurur, istenen programı yavaşlatır.
//! Soketten bağlanan kullanıcı yalnız kendi programlarını yönetir; kim olduğunu çekirdek söyler.
use beacon_hizmet::{SOKET, birim, nft::{self, Kural}, sayac};
use serde_json::{Map, Value, json};
use std::{collections::{BTreeMap, HashMap}, fs, io::{BufRead, BufReader, Read, Write}, os::{fd::AsRawFd, unix::{fs::{MetadataExt, PermissionsExt}, net::{UnixListener, UnixStream}}}, path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed}}, thread, time::{Duration, Instant}};

type Sahip = Option<u32>;
type Trafik = BTreeMap<(Sahip, String), [u64; 2]>;
const GUN: usize = 62;
static DUR: AtomicBool = AtomicBool::new(false);
extern "C" fn dur(_: i32) { DUR.store(true, Relaxed); }

#[derive(Clone, Copy, Default, PartialEq)]
struct Istek { durdur: bool, inen: u32, cikan: u32 }
#[derive(Default)]
struct Durum {
    cg: PathBuf, veri: PathBuf, onceki: HashMap<(String, u64), u64>, sayac: HashMap<String, u64>, adlar: HashMap<u64, (Sahip, String)>,
    toplam: Trafik, genel: [u64; 2], gunler: BTreeMap<String, Trafik>, kural: BTreeMap<(u32, String), Istek>, yazili: Vec<Kural>, okundu: Option<Instant>, kirli: bool, hata: String,
}
fn gun() -> String { unsafe { let t = libc::time(std::ptr::null_mut()); let mut a: libc::tm = std::mem::zeroed(); libc::localtime_r(&t, &mut a); format!("{:04}-{:02}-{:02}", a.tm_year + 1900, a.tm_mon + 1, a.tm_mday) } }
fn ad(s: &Sahip, a: &str) -> String { format!("{}/{a}", s.map_or(String::new(), |u| u.to_string())) }
fn ayir(s: &str) -> Option<(Sahip, String)> { let (u, a) = s.split_once('/')?; Some((if u.is_empty() { None } else { Some(u.parse().ok()?) }, a.into())) }
/// Yarım dosya kalmasın diye önce yanına yazılır.
fn yaz(y: &Path, v: &Value) -> std::io::Result<()> { let g = y.with_extension("yeni"); let mut f = fs::File::create(&g)?; f.write_all(v.to_string().as_bytes())?; f.sync_all()?; fs::rename(g, y) }
impl Durum {
    fn oku(cg: PathBuf, veri: PathBuf) -> Self {
        let mut d = Durum { cg, veri, ..Default::default() };
        let j = |a: &str| fs::read_to_string(d.veri.join(a)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).unwrap_or_default();
        let (g, k) = (j("gunler.json"), j("kurallar.json"));
        for (gn, v) in g.as_object().into_iter().flatten() { let t = d.gunler.entry(gn.clone()).or_default(); for (a, x) in v.as_object().into_iter().flatten() { if let Some(a) = ayir(a) { t.insert(a, [x[0].as_u64().unwrap_or(0), x[1].as_u64().unwrap_or(0)]); } } }
        for (a, x) in k.as_object().into_iter().flatten() { if let Some((Some(u), a)) = ayir(a) { d.kural.insert((u, a), Istek { durdur: x["durdur"] == true, inen: x["inen"].as_u64().unwrap_or(0) as u32, cikan: x["cikan"].as_u64().unwrap_or(0) as u32 }); } }
        d
    }
    fn kaydet(&mut self) {
        if !self.kirli { return; } self.kirli = false;
        while self.gunler.len() > GUN { self.gunler.pop_first(); }
        let v: Map<String, Value> = self.gunler.iter().map(|(g, t)| (g.clone(), Value::Object(t.iter().map(|((s, a), x)| (ad(s, a), json!(x))).collect()))).collect();
        if let Err(h) = yaz(&self.veri.join("gunler.json"), &Value::Object(v)) { eprintln!("günlük toplam yazılamadı: {h}"); }
    }
    fn kural_kaydet(&self) -> Result<(), String> { let v: Map<String, Value> = self.kural.iter().map(|((u, a), k)| (ad(&Some(*u), a), json!({ "durdur": k.durdur, "inen": k.inen, "cikan": k.cikan }))).collect(); yaz(&self.veri.join("kurallar.json"), &Value::Object(v)).map_err(|h| format!("Kural kaydedilemedi: {h}")) }
    /// cgroup'ların numarası ve kimin olduğu. Kapanan programın adı, sayacı okunana kadar tutulur.
    fn tara(&mut self) {
        fn alt(y: &Path) -> impl Iterator<Item = (PathBuf, u64)> { fs::read_dir(y).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).filter_map(|e| Some((e.path(), e.metadata().ok()?.ino()))) }
        let mut l: Vec<(PathBuf, u64)> = alt(&self.cg.join("system.slice")).collect();
        for (u, _) in alt(&self.cg.join("user.slice")) { for (h, _) in alt(&u) { for (d, _) in alt(&h) { l.extend(alt(&d)); } } }
        if self.adlar.len() > 20000 { self.adlar.clear(); }
        for (y, n) in l { if let Some(k) = y.strip_prefix(&self.cg).ok().and_then(|y| birim::yol(&y.to_string_lossy())) { self.adlar.insert(n, k); } }
    }
    fn kuralla(&mut self) {
        let l: Vec<Kural> = self.kural.iter().map(|((u, a), k)| { let mut no: Vec<u64> = self.adlar.iter().filter(|(_, (s, b))| *s == Some(*u) && a == b).map(|x| *x.0).collect(); no.sort(); Kural { no, durdur: k.durdur, inen: k.inen, cikan: k.cikan } }).filter(|k| !k.no.is_empty()).collect();
        if l == self.yazili { return; }
        match nft::calistir(&["-f", "-"], &nft::kurallar(&l)) { Ok(_) => { self.yazili = l; self.hata.clear(); } Err(h) => { eprintln!("kural yazılamadı: {h}"); self.hata = "Kural uygulanamadı.".into(); } }
    }
    /// Açık cgroup'ları bırakır; kapananların numarası çekirdekte yeniden kullanılabilir.
    fn ayikla(&mut self) { self.adlar.clear(); self.tara(); }
    fn say(&mut self) {
        self.tara(); self.okundu = Some(Instant::now());
        let no = |y: &str| fs::metadata(self.cg.join(y.trim_start_matches('/'))).ok().map(|m| m.ino());
        let o = match sayac::oku().ok().or_else(|| nft::coz(&nft::calistir(&["-j", "list", "table", "inet", "beacon"], "").ok()?, no)) {
            Some(o) if o.sayac.contains_key("toplam_gelen") => o,
            // Tablo başka bir program tarafından silinmiş: yeniden kurulur.
            _ => { match nft::calistir(&["-f", "-"], &nft::tablo()) { Ok(_) => { self.onceki.clear(); self.sayac.clear(); self.yazili.clear(); self.hata.clear(); } Err(h) => { eprintln!("tablo kurulamadı: {h}"); self.hata = "nftables tablosu kurulamadı.".into(); } } return; }
        };
        let g = gun(); let mut yeni = HashMap::new();
        for ((kume, e), n) in o.kume {
            let on = self.onceki.get(&(kume.clone(), e)).copied().unwrap_or(0); let fark = if n >= on { n - on } else { n };
            if fark > 0 {
                let s = self.adlar.get(&e).cloned(); let sistem = kume.starts_with('s');
                // Kullanıcı programları 5. düzeyden, sistem hizmetleri 2. düzeyden sayılır.
                if let Some(s) = s.filter(|s| s.0.is_none() == sistem) { let y = usize::from(kume.ends_with("giden")); self.toplam.entry(s.clone()).or_default()[y] += fark; self.gunler.entry(g.clone()).or_default().entry(s).or_default()[y] += fark; self.kirli = true; }
            }
            yeni.insert((kume, e), n);
        }
        self.onceki = yeni;
        for (a, n) in o.sayac {
            let on = self.sayac.insert(a.clone(), n).unwrap_or(0); let fark = if n >= on { n - on } else { n }; if fark == 0 { continue; } let y = usize::from(a.ends_with("giden")); self.genel[y] += fark; self.kirli = true;
            let t = self.gunler.entry(g.clone()).or_default(); t.entry((None, "*".into())).or_default()[y] += fark;
            if a.starts_with("kap") { let s = (None, "kap".to_string()); self.toplam.entry(s.clone()).or_default()[y] += fark; t.entry(s).or_default()[y] += fark; }
        }
    }
    /// Kullanıcının göreceği kısım: kendi programları ve sistem hizmetleri
    fn suz(t: &Trafik, uid: u32) -> Value { Value::Object(t.iter().filter(|((s, _), _)| s.is_none() || *s == Some(uid)).map(|((s, a), x)| (if s.is_some() { a.clone() } else { format!("/{a}") }, json!(x))).collect()) }
    fn cevapla(&mut self, i: &Value, uid: u32) -> Result<Value, String> {
        match i["k"].as_str() {
            Some("durum") => {
                if self.okundu.is_none_or(|t| t.elapsed() > Duration::from_millis(250)) { self.say(); self.kuralla(); }
                let k: Map<String, Value> = self.kural.iter().filter(|((u, _), _)| *u == uid).map(|((_, a), k)| (a.clone(), json!({ "durdur": k.durdur, "inen": k.inen, "cikan": k.cikan }))).collect(); let g = gun();
                Ok(json!({ "surum": env!("CARGO_PKG_VERSION"), "programlar": Self::suz(&self.toplam, uid), "genel": self.genel, "bugun": Self::suz(self.gunler.get(&g).unwrap_or(&Trafik::new()), uid), "gun": g, "kurallar": k, "uyari": self.hata }))
            }
            Some("gunler") => Ok(json!({ "gunler": self.gunler.iter().map(|(g, t)| (g.clone(), Self::suz(t, uid))).collect::<Map<_, _>>() })),
            Some("kural") => {
                let a = i["a"].as_str().filter(|a| !a.is_empty() && a.len() < 200 && !a.chars().any(char::is_control)).ok_or("Program belli değil.")?;
                let h = |x: &str| i[x].as_u64().unwrap_or(0).min(1_000_000) as u32; let k = Istek { durdur: i["durdur"] == true, inen: h("inen"), cikan: h("cikan") }; let y = (uid, a.to_string());
                if !self.kural.contains_key(&y) && self.kural.keys().filter(|k| k.0 == uid).count() >= 200 { return Err("Çok fazla kural var.".into()); }
                let eski = if k == Istek::default() { self.kural.remove(&y) } else { self.kural.insert(y.clone(), k) }; self.ayikla(); self.kuralla();
                if !self.hata.is_empty() { match eski { Some(e) => { self.kural.insert(y, e); } None => { self.kural.remove(&y); } } return Err(self.hata.clone()); }
                self.kural_kaydet()?; Ok(json!({}))
            }
            Some("sil") => { for t in self.gunler.values_mut() { t.retain(|(s, _), _| *s != Some(uid)); } self.kirli = true; self.kaydet(); Ok(json!({})) }
            _ => Err("Bilinmeyen istek".into()),
        }
    }
}
/// Yeni cgroup'ları çekirdekten öğrenir; yoklamaya gerek kalmaz.
struct Goz(i32);
impl Goz {
    fn yeni() -> Self { Goz(unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) }) }
    fn izle(&self, y: &Path) { if let Ok(c) = std::ffi::CString::new(y.as_os_str().as_encoded_bytes()) { unsafe { libc::inotify_add_watch(self.0, c.as_ptr(), libc::IN_CREATE | libc::IN_ONLYDIR); } } }
    /// Program açılabilecek klasörler. Aynı klasörü yeniden eklemek zararsızdır.
    fn kur(&self, cg: &Path) {
        let alt = |y: &Path| fs::read_dir(y).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect::<Vec<_>>();
        self.izle(&cg.join("system.slice")); self.izle(&cg.join("user.slice"));
        for u in alt(&cg.join("user.slice")) { self.izle(&u); for h in alt(&u) { if h.extension().is_some_and(|x| x == "service") { self.izle(&h); for d in alt(&h) { if d.extension().is_some_and(|x| x == "slice") { self.izle(&d); } } } } }
    }
    /// Yeni bir şey açıldıysa `true`
    fn bekle(&self, ms: i32) -> bool {
        let mut p = libc::pollfd { fd: self.0, events: libc::POLLIN, revents: 0 }; if unsafe { libc::poll(&mut p, 1, ms) } <= 0 { return false; }
        let mut t = [0u8; 8192]; while unsafe { libc::read(self.0, t.as_mut_ptr().cast(), t.len()) } > 0 {} true
    }
}
fn kimlik(s: &UnixStream) -> Option<u32> { let mut c = libc::ucred { pid: 0, uid: 0, gid: 0 }; let mut n = size_of::<libc::ucred>() as u32; let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut c).cast(), &mut n) }; (r == 0).then_some(c.uid) }
fn konus(s: UnixStream, d: &Mutex<Durum>) -> Option<()> {
    let uid = kimlik(&s)?; s.set_read_timeout(Some(Duration::from_secs(60))).ok()?; s.set_write_timeout(Some(Duration::from_secs(5))).ok()?; let mut o = BufReader::new(s);
    loop {
        let mut l = String::new(); if (&mut o).take(4096).read_line(&mut l).ok()? == 0 || !l.ends_with('\n') { return None; }
        let v = serde_json::from_str::<Value>(&l).map_err(|_| "Anlaşılmayan istek".to_string()).and_then(|i| d.lock().unwrap().cevapla(&i, uid)).unwrap_or_else(|h| json!({ "hata": h }));
        writeln!(o.get_mut(), "{v}").ok()?;
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let sec = |n: &str, v: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).map_or_else(|| PathBuf::from(v), PathBuf::from);
    if a.iter().any(|x| x == "--surum") { println!("beacon-hizmet {}", env!("CARGO_PKG_VERSION")); return; }
    if a.iter().any(|x| x == "--temizle") { let _ = nft::calistir(&["delete", "table", "inet", "beacon"], ""); return; }
    let soket = sec("--soket", SOKET);
    unsafe { libc::signal(libc::SIGTERM, dur as *const () as usize); libc::signal(libc::SIGINT, dur as *const () as usize); }
    let mut d = Durum::oku(sec("--cgroup", "/sys/fs/cgroup"), sec("--veri", "/var/lib/beacon"));
    if let Err(h) = nft::calistir(&["-f", "-"], &nft::tablo()) { eprintln!("nftables tablosu kurulamadı: {h}"); std::process::exit(1); }
    d.say(); d.kuralla(); let d = Arc::new(Mutex::new(d));
    let _ = fs::remove_file(&soket); let l = UnixListener::bind(&soket).unwrap_or_else(|h| { eprintln!("{}: {h}", soket.display()); std::process::exit(1) }); let _ = fs::set_permissions(&soket, fs::Permissions::from_mode(0o666));
    let (e, acik) = (d.clone(), Arc::new(AtomicUsize::new(0)));
    thread::spawn(move || for s in l.incoming().flatten() { if acik.load(Relaxed) >= 24 { continue; } acik.fetch_add(1, Relaxed); let (d, k) = (e.clone(), acik.clone()); thread::spawn(move || { konus(s, &d); k.fetch_sub(1, Relaxed); }); });
    let (mut son, mut kayit, goz) = (Instant::now(), Instant::now(), Goz::yeni()); let cg = d.lock().unwrap().cg.clone(); goz.kur(&cg);
    while !DUR.load(Relaxed) {
        // Yeni program: adı öğrenilir, durdurulmuşsa ya da sınırlıysa bağlanmadan yakalanır.
        if goz.bekle(30_000) { goz.kur(&cg); let mut d = d.lock().unwrap(); d.tara(); if !d.kural.is_empty() { d.kuralla(); } }
        let mut d = d.lock().unwrap();
        if son.elapsed() >= Duration::from_secs(29) { son = Instant::now(); d.say(); d.kuralla(); }
        if kayit.elapsed() > Duration::from_secs(300) { kayit = Instant::now(); d.kaydet(); if d.adlar.len() > 2000 { d.ayikla(); } }
    }
    let mut d = d.lock().unwrap(); d.say(); d.kaydet(); let _ = nft::calistir(&["delete", "table", "inet", "beacon"], ""); let _ = fs::remove_file(&soket);
}

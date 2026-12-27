//! "İnternet niye yavaş?" Sırayla bakar: bağlantı, modem, internet, DNS, giriş sayfası, hız. İlk bozuk halka nedeni söyler.
use serde_json::{Value, json};
use std::{fs, io::{Read, Write}, net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket}, process::Command, sync::mpsc, thread, time::{Duration, Instant}};

#[derive(Debug, Default, Clone, PartialEq)] pub struct Yanki { pub giden: u32, pub gelen: u32, pub ort: f64, pub oynama: f64 }
impl Yanki { pub fn kayip(&self) -> u32 { (self.giden - self.gelen) * 100 / self.giden.max(1) } }
/// Yönetici yetkisi istemeyen ICMP yankısı
pub fn yanki(a: Ipv4Addr, kac: u32, ara: u64) -> Option<Yanki> {
    unsafe {
        let s = libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, libc::IPPROTO_ICMP); if s < 0 { return None; }
        let t = libc::timeval { tv_sec: 0, tv_usec: 20_000 }; libc::setsockopt(s, libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&raw const t).cast(), size_of_val(&t) as u32); let mut h: libc::sockaddr_in = std::mem::zeroed(); h.sin_family = libc::AF_INET as u16; h.sin_addr.s_addr = u32::from_ne_bytes(a.octets());
        let bas = Instant::now(); let mut at = vec![]; let mut sure: Vec<Option<f64>> = vec![None; kac as usize]; let mut b = [0u8; 1500];
        loop {
            let g = bas.elapsed().as_millis() as u64; if at.len() < kac as usize && g >= at.len() as u64 * ara { let i = at.len() as u16; let mut p = [0u8; 56]; p[0] = 8; p[6..8].copy_from_slice(&i.to_be_bytes()); at.push(Instant::now()); libc::sendto(s, p.as_ptr().cast(), p.len(), 0, (&raw const h).cast(), size_of_val(&h) as u32); }
            let n = libc::recv(s, b.as_mut_ptr().cast(), b.len(), 0); if n >= 8 && b[0] == 0 { let i = u16::from_be_bytes([b[6], b[7]]) as usize; if i < at.len() && sure[i].is_none() { sure[i] = Some(at[i].elapsed().as_secs_f64() * 1000.0); } }
            if sure.iter().all(Option::is_some) || at.len() == kac as usize && at.last().is_some_and(|t| t.elapsed() > Duration::from_millis(1200)) { break; }
        }
        libc::close(s); let l: Vec<f64> = sure.into_iter().flatten().collect(); let ort = l.iter().sum::<f64>() / l.len().max(1) as f64; let oy = l.windows(2).map(|x| (x[0] - x[1]).abs()).sum::<f64>() / l.len().saturating_sub(1).max(1) as f64; Some(Yanki { giden: kac, gelen: l.len() as u32, ort, oynama: oy })
    }
}
/// Varsayılan yol: (aygıt, ağ geçidi)
pub fn yol() -> Option<(String, Ipv4Addr)> { let a = crate::trafik::cikis_aygiti()?; let g = fs::read_to_string("/proc/net/route").ok()?.lines().find_map(|l| { let p: Vec<&str> = l.split_whitespace().collect(); (p.first() == Some(&a.as_str()) && p.get(1) == Some(&"00000000")).then(|| u32::from_str_radix(p[2], 16).ok()).flatten() })?; Some((a, Ipv4Addr::from(g.to_ne_bytes()))) }
fn sinirli<T: Send + 'static>(sn: u64, f: impl FnOnce() -> T + Send + 'static) -> Option<T> { let (g, a) = mpsc::channel(); thread::spawn(move || { let _ = g.send(f()); }); a.recv_timeout(Duration::from_secs(sn)).ok() }
/// Verilen sunucuya doğrudan A sorusu: süre (ms)
pub fn dns_sor(sunucu: IpAddr, ad: &str) -> Option<f64> {
    let mut p = vec![0x3b, 0x07, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]; for k in ad.split('.') { p.push(k.len() as u8); p.extend(k.bytes()); } p.extend([0, 0, 1, 0, 1]);
    let s = UdpSocket::bind(if sunucu.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }).ok()?; s.set_read_timeout(Some(Duration::from_millis(1500))).ok()?; s.connect(SocketAddr::new(sunucu, 53)).ok()?; let mut b = [0u8; 1500];
    for _ in 0..2 { let t = Instant::now(); s.send(&p).ok()?; if let Ok(n) = s.recv(&mut b) && n > 12 && b[..2] == p[..2] && b[3] & 15 == 0 { return Some(t.elapsed().as_secs_f64() * 1000.0); } } None
}
fn dns_sunuculari() -> Vec<IpAddr> {
    let r = Command::new("resolvectl").arg("dns").output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default(); let ayikla = |s: &str| s.split_whitespace().filter_map(|x| x.split(['#', '%']).next()?.parse::<IpAddr>().ok()).collect::<Vec<_>>();
    // tailscale0'ın sunucusu yalnız Tailscale adlarını bilir.
    let mut l: Vec<IpAddr> = r.lines().filter(|l| !l.contains("(tailscale")).flat_map(|l| ayikla(l.split_once(':').map_or("", |x| x.1))).collect(); if l.is_empty() { l = fs::read_to_string("/etc/resolv.conf").unwrap_or_default().lines().filter_map(|l| l.strip_prefix("nameserver")).flat_map(ayikla).collect(); } l.dedup();
    // Dışarı IPv6 yoksa o sunucular zaten kullanılmaz.
    if !fs::read_to_string("/proc/net/if_inet6").unwrap_or_default().lines().any(|l| matches!(l.as_bytes().first(), Some(b'2' | b'3'))) { l.retain(IpAddr::is_ipv4); } l
}
/// Şifresiz bir adrese gider; 204 yerine başka şey dönerse arada giriş sayfası vardır.
fn giris_sayfasi() -> Option<Result<(), String>> {
    let ad = "connectivitycheck.gstatic.com"; let a = sinirli(5, move || (ad, 80).to_socket_addrs().ok().and_then(|mut x| x.find(SocketAddr::is_ipv4))).flatten()?; let mut s = TcpStream::connect_timeout(&a, Duration::from_secs(4)).ok()?; let _ = s.set_read_timeout(Some(Duration::from_secs(4)));
    s.write_all(format!("GET /generate_204 HTTP/1.1\r\nHost: {ad}\r\nConnection: close\r\n\r\n").as_bytes()).ok()?; let mut b = [0u8; 4096]; let n = s.read(&mut b).ok()?; let c = String::from_utf8_lossy(&b[..n]).into_owned(); let kod = c.split_whitespace().nth(1)?.to_string(); if kod == "204" { return Some(Ok(())); }
    Some(Err(c.lines().find_map(|l| l.split_once(':').filter(|x| x.0.eq_ignore_ascii_case("location")).map(|x| x.1.trim().to_string())).filter(|u| u.starts_with("http://") || u.starts_with("https://")).unwrap_or_else(|| "http://neverssl.com".into())))
}
fn sayi(x: f64) -> String { if x < 10.0 { format!("{x:.1}").replace('.', ",") } else { format!("{x:.0}") } }
/// Her adım bitince `f` çağrılır. `ag`: ağ bölümünün hâli, `trafik`: ölçülen programlar. Sonuç, bulunan nedendir.
pub fn bak(ag: &Value, trafik: impl Fn() -> Value, f: impl Fn(Value)) -> Value {
    let adim = |k: &str, ad: &str, d: &str, m: String| f(json!({ "k": k, "ad": ad, "durum": d, "metin": m })); let basla = |k: &str, ad: &str| f(json!({ "k": k, "ad": ad, "durum": "bakiyor", "metin": "" }));
    let son = |baslik: &str, metin: String, eylem: Value| { json!({ "baslik": baslik, "metin": metin, "eylem": eylem, "iyi": false }) }; let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    // 1. Bağlantı
    basla("bag", "Bağlantı"); let Some((aygit, gecit)) = yol() else {
        let w = &ag["wifi"]; let kablo = ag["kablo"].as_array().into_iter().flatten().any(|k| k["takili"] == true); let (m, e) = if kablo { ("Kablo takılı ama adres alınamadı. Modemi kapatıp aç, sonra yeniden dene.", Value::Null) } else if !w.is_null() && ag["wifiAcik"] == false { ("Kablo takılı değil, Wi-Fi de kapalı.", json!({ "k": "wifi-ac", "ad": "Wi-Fi'yi aç" })) } else { ("Kablo takılı değil, bir Wi-Fi ağına da bağlı değilsin.", json!({ "k": "aglar", "ad": "Ağları göster" })) };
        adim("bag", "Bağlantı", "sorun", m.into()); return son("Bilgisayar ağa bağlı değil", m.into(), e);
    };
    let mut yavas = Value::Null; let kablo = ag["kablo"].as_array().into_iter().flatten().find(|k| s(&k["ad"]) == aygit); let hiz = kablo.and_then(|k| k["hiz"].as_u64()).unwrap_or(0); let wifi = s(&ag["wifi"]["ad"]) == aygit; let guc = ag["aglar"].as_array().into_iter().flatten().find(|a| a["bagli"] == true).and_then(|a| a["guc"].as_u64()).unwrap_or(100);
    if kablo.is_some() && (1..=100).contains(&hiz) { let m = format!("Kablo {hiz} Mb/sn ile bağlı. Gigabit için sekiz telli, sağlam bir kablo gerekir."); adim("bag", "Bağlantı", "uyari", m.clone()); yavas = son("Kablo hızı düşürüyor", format!("{m} Kabloyu ya da modemdeki yuvayı değiştirip dene."), Value::Null); }
    else if wifi && guc < 40 { let m = format!("Wi-Fi sinyali zayıf, %{guc}."); adim("bag", "Bağlantı", "uyari", m.clone()); yavas = son("Wi-Fi sinyali zayıf", format!("{m} Modeme yaklaş ya da varsa 5 GHz yerine 2,4 GHz ağını dene."), json!({ "k": "aglar", "ad": "Ağları göster" })); }
    else { adim("bag", "Bağlantı", "tamam", if hiz > 0 { format!("Kablo, {hiz} Mb/sn") } else if wifi { format!("Wi-Fi, sinyal %{guc}") } else { aygit.clone() }); }
    // 2. Modem
    basla("modem", "Modem"); let m = yanki(gecit, 10, 100).unwrap_or_default(); let komsu = || Command::new("ip").args(["neigh", "show", &gecit.to_string()]).output().is_ok_and(|o| { let s = String::from_utf8_lossy(&o.stdout).into_owned(); s.contains("lladdr") && !s.contains("FAILED") });
    // Bazı modemler yankıya cevap vermez; donanım adresi görünüyorsa oradadır.
    if m.gelen == 0 && !gecit.is_unspecified() && !komsu() { let t = "Modem yanıt vermiyor. Fişini çekip on saniye sonra tak."; adim("modem", "Modem", "sorun", t.into()); return son("Sorun modemde", t.into(), Value::Null); }
    let modem_kotu = m.gelen > 0 && (m.kayip() >= 20 || m.ort > 40.0);
    if m.gelen == 0 { adim("modem", "Modem", "tamam", "Görünüyor, yankıya cevap vermiyor".into()); } else if modem_kotu { let t = if m.kayip() >= 20 { format!("Modeme giden paketlerin %{} kadarı kayboluyor.", m.kayip()) } else { format!("Modem {} ms'de yanıt veriyor, 5 ms'nin altında olmalıydı.", sayi(m.ort)) }; adim("modem", "Modem", "uyari", t.clone()); if yavas.is_null() { yavas = son(if wifi { "Sorun Wi-Fi'de" } else { "Sorun kabloda ya da modemde" }, format!("{t} {}", if wifi { "Modeme yaklaş ya da başka bir kanal seç." } else { "Kabloyu değiştir, olmazsa modemi yeniden başlat." }), Value::Null); } } else { adim("modem", "Modem", "tamam", format!("{} ms", sayi(m.ort))); }
    // 3. İnternet
    basla("net", "İnternet"); let hedef = [Ipv4Addr::new(1, 1, 1, 1), Ipv4Addr::new(8, 8, 8, 8), Ipv4Addr::new(9, 9, 9, 9)]; let y = thread::spawn(move || yanki(hedef[0], 20, 100).filter(|y| y.gelen > 0).or_else(|| yanki(hedef[1], 20, 100)).unwrap_or_default());
    let (g, a) = mpsc::channel(); for h in hedef { let g = g.clone(); thread::spawn(move || { let t = Instant::now(); let _ = g.send(TcpStream::connect_timeout(&SocketAddr::from((h, 443)), Duration::from_secs(4)).ok().map(|_| t.elapsed().as_secs_f64() * 1000.0)); }); } drop(g); let tcp = a.iter().flatten().next(); let i = y.join().unwrap_or_default();
    if tcp.is_none() && i.gelen == 0 {
        // Dışarı kapalıyken bile giriş sayfası çıkabilir.
        if let Some(Err(u)) = giris_sayfasi() { adim("net", "İnternet", "sorun", "Ağ giriş yapmanı bekliyor.".into()); return son("Ağ giriş istiyor", "Bu ağ, internete çıkmadan önce bir sayfada giriş yapmanı ya da onay vermeni istiyor.".into(), json!({ "k": "ac", "ad": "Giriş sayfasını aç", "adres": u })); }
        let t = "Modem çalışıyor ama dışarı çıkamıyor. Modemdeki internet ışığına bak; yanmıyorsa sorun hatta ya da servis sağlayıcıda."; adim("net", "İnternet", "sorun", "Dışarıdan yanıt yok".into()); return son("Modem internete çıkamıyor", t.into(), Value::Null);
    }
    let net_kotu = i.gelen > 0 && (i.kayip() >= 10 || i.ort > 150.0 || i.oynama > 50.0);
    adim("net", "İnternet", if net_kotu { "uyari" } else { "tamam" }, if i.gelen > 0 { format!("{} ms{}{}", sayi(i.ort), if i.kayip() > 0 { format!(", %{} kayıp", i.kayip()) } else { String::new() }, if i.oynama > 15.0 { format!(", {} ms oynuyor", sayi(i.oynama)) } else { String::new() }) } else { format!("{} ms", sayi(tcp.unwrap_or(0.0))) });
    // 4. DNS
    basla("dns", "DNS"); let ornek = "example.com"; let t = Instant::now(); let sistem = sinirli(8, move || (ornek, 443).to_socket_addrs().is_ok()).unwrap_or(false); let sistem_ms = t.elapsed().as_secs_f64() * 1000.0; let l = dns_sunuculari(); let kendi: Vec<(IpAddr, Option<f64>)> = l.iter().take(3).map(|x| (*x, dns_sor(*x, ornek))).collect(); let acik = dns_sor(hedef[0].into(), ornek);
    if !sistem {
        let bagli = kablo.map(|k| (s(&k["kayit"]), s(&k["yol"]))).or_else(|| wifi.then(|| (s(&ag["wifi"]["kayit"]), s(&ag["wifi"]["yol"])))); let ad = kendi.iter().filter(|x| x.1.is_none()).map(|x| x.0.to_string()).collect::<Vec<_>>().join(", ");
        let t = if ad.is_empty() { "Site adları çözülemiyor.".to_string() } else { format!("DNS sunucun ({ad}) yanıt vermiyor. İnternet var ama siteler adıyla bulunamıyor.") }; adim("dns", "DNS", "sorun", t.clone());
        return son("Sorun DNS'te", if acik.is_some() { format!("{t} Cloudflare'in sunucusu yanıt veriyor, ona geçebilirsin.") } else { t }, match bagli { Some((k, y)) if acik.is_some() && !k.is_empty() => json!({ "k": "dns", "ad": "DNS'i 1.1.1.1 yap", "kayit": k, "aygit": y }), _ => Value::Null });
    }
    let olen = kendi.iter().filter(|x| x.1.is_none()).count(); let dns_kotu = sistem_ms > 800.0; let bir_olu = olen > 0 && olen < kendi.len();
    adim("dns", "DNS", if dns_kotu || bir_olu { "uyari" } else { "tamam" }, if dns_kotu && !bir_olu { format!("{} ms, yavaş", sayi(sistem_ms)) } else if bir_olu { format!("{} yanıt vermiyor, öteki çalışıyor", kendi.iter().find(|x| x.1.is_none()).unwrap().0) } else { format!("{} ms", sayi(kendi.iter().filter_map(|x| x.1).fold(f64::MAX, f64::min).min(sistem_ms))) });
    if dns_kotu && yavas.is_null() { yavas = son("DNS yavaş", "Siteler geç açılmaya başlıyor, açıldıktan sonra hızlanıyorsa nedeni bu. Ağ ayrıntılarından başka bir DNS seçebilirsin.".into(), json!({ "k": "aglar", "ad": "DNS'i değiştir" })); }
    // 5. Giriş sayfası
    basla("giris", "Giriş sayfası"); match giris_sayfasi() { Some(Err(u)) => { adim("giris", "Giriş sayfası", "sorun", "Ağ giriş yapmanı bekliyor.".into()); return son("Ağ giriş istiyor", "Bu ağ, internete çıkmadan önce bir sayfada giriş yapmanı ya da onay vermeni istiyor.".into(), json!({ "k": "ac", "ad": "Giriş sayfasını aç", "adres": u })); } Some(Ok(())) => adim("giris", "Giriş sayfası", "tamam", "Yok".into()), None => adim("giris", "Giriş sayfası", "uyari", "Bakılamadı".into()) }
    // 6. Kim kullanıyor
    basla("kim", "Kullanım"); let _ = trafik(); thread::sleep(Duration::from_millis(1500)); let t = trafik(); let h = |v: &Value| v[0].as_u64().unwrap_or(0) + v[1].as_u64().unwrap_or(0); let mb = |x: u64| sayi(x as f64 / 1e6); let bas = t["programlar"].as_array().into_iter().flatten().max_by_key(|p| h(&p["hiz"])).filter(|p| h(&p["hiz"]) > 1_000_000);
    if let Some(p) = bas { let ad = s(&p["ad"]); let m = format!("{ad} şu an {} MB/sn kullanıyor", mb(h(&p["hiz"]))); let dolu = net_kotu || modem_kotu || h(&p["hiz"]) > 4_000_000; adim("kim", "Kullanım", if dolu { "uyari" } else { "tamam" }, m.clone());
        if dolu { return son(&format!("{ad} interneti dolduruyor"), format!("{m}. Yavaşlatırsan ya da durdurursan öbürleri hızlanır."), json!({ "k": "program", "ad": format!("{ad} için sınır koy"), "a": p["a"] })); } } else { adim("kim", "Kullanım", "tamam", format!("Toplam {} MB/sn", mb(h(&t["hiz"])))); }
    if !yavas.is_null() { return yavas; }
    if net_kotu { return son("Sorun servis sağlayıcıda ya da hatta", format!("Modemin sağlam ama dışarısı {}. Bir süre sonra düzelmezse servis sağlayıcını ara; bu değerleri söyle.", if i.kayip() >= 10 { format!("paketlerin %{} kadarını kaybediyor", i.kayip()) } else { format!("{} ms'de yanıt veriyor", sayi(i.ort)) }), Value::Null); }
    json!({ "baslik": "Bağlantında sorun görünmüyor", "metin": format!("Modem {}, internet {}, DNS çalışıyor. Tek bir site yavaşsa sorun büyük ihtimalle o sitede.", if m.gelen > 0 { format!("{} ms", sayi(m.ort)) } else { "yerinde".into() }, if i.gelen > 0 { format!("{} ms", sayi(i.ort)) } else { "açık".into() }), "eylem": null, "iyi": true })
}

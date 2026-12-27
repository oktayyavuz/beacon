//! Beacon testleri için sahte NetworkManager ve BlueZ. Yalnız DBUS_SYSTEM_BUS_ADDRESS ile verilen özel veri yolunda çalışır.
//! Ağlar: "Ev" (parola dogruparola), "Kafe" (açık), "Kurum" (802.1X), "Yavaş" (hiç yanıt vermez). Emirler stdin'den: kablo 0|1, sarj N
use std::{collections::HashMap, sync::{Arc, Mutex}, time::Duration};
use zbus::{Connection, ObjectPath, OwnedObjectPath, OwnedVariant, Variant, block_on, connection::Builder, fdo::{self, ObjectManager}, interface, message::Header, object_server::SignalEmitter};
type Ayar = HashMap<String, HashMap<String, OwnedVariant>>;
const NM: &str = "/org/freedesktop/NetworkManager";
fn o(s: &str) -> OwnedObjectPath { ObjectPath::try_from(s.to_string()).unwrap().into() }
fn d<'a>(v: impl Into<Variant<'a>>) -> OwnedVariant { v.into().try_to_owned().unwrap() }
fn yaz(s: String) { println!("{s}"); }
fn metin(a: &Ayar, b: &str, k: &str) -> String { a.get(b).and_then(|x| x.get(k)).and_then(|v| <&str>::try_from(v).ok()).unwrap_or("").to_string() }
fn ssid(a: &Ayar) -> String { a.get("802-11-wireless").and_then(|x| x.get("ssid")).and_then(|v| Vec::<u8>::try_from(v.try_clone().unwrap()).ok()).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default() }
#[derive(Default)] struct Ortak { ajan: Option<String>, no: u32, ayar: HashMap<String, Ayar> }
type Or = Arc<Mutex<Ortak>>;
#[derive(Debug, zbus::DBusError)] #[zbus(prefix = "org.freedesktop.NetworkManager.Settings.Connection")] enum KH { #[zbus(error)] ZBus(zbus::Error), InvalidProperty(String) }

struct Nm { wifi: bool, or: Or }
#[interface(name = "org.freedesktop.NetworkManager")]
impl Nm {
    #[zbus(property)] fn wireless_enabled(&self) -> bool { self.wifi }
    #[zbus(property)] fn set_wireless_enabled(&mut self, v: bool) { yaz(format!("wifi {v}")); self.wifi = v; }
    #[zbus(property)] fn wireless_hardware_enabled(&self) -> bool { true }
    #[zbus(property)] fn connectivity(&self) -> u32 { 4 }
    async fn activate_connection(&self, k: OwnedObjectPath, a: OwnedObjectPath, _n: OwnedObjectPath, #[zbus(connection)] c: &Connection) -> fdo::Result<OwnedObjectPath> { etkinlestir(c, &self.or, k.as_str(), a.as_str()).await }
    async fn add_and_activate_connection(&self, a: Ayar, ay: OwnedObjectPath, _n: OwnedObjectPath, #[zbus(connection)] c: &Connection) -> Result<(OwnedObjectPath, OwnedObjectPath), KH> {
        let p = metin(&a, "802-11-wireless-security", "psk"); if a.contains_key("802-11-wireless-security") && p.len() < 8 { return Err(KH::InvalidProperty("802-11-wireless-security.psk: geçersiz".into())); }
        yaz(format!("eklendi {} {}", ssid(&a), metin(&a, "802-11-wireless-security", "key-mgmt"))); let y = kayit(c, &self.or, a).await; let e = etkinlestir(c, &self.or, &y, ay.as_str()).await.map_err(|h| KH::InvalidProperty(h.to_string()))?; Ok((o(&y), e))
    }
    async fn deactivate_connection(&self, e: OwnedObjectPath, #[zbus(connection)] c: &Connection) { yaz(format!("kesildi {}", e.as_str())); let s = c.object_server(); if let Ok(i) = s.interface::<_, Etkin>(e.as_str()).await { i.get_mut().await.durum = 4; } let _ = s.remove::<Etkin, _>(e.as_str()).await; if let Ok(i) = s.interface::<_, Aygit>(format!("{NM}/Devices/3")).await { let mut g = i.get_mut().await; if g.etkin.as_str() == e.as_str() { g.durum = 30; g.etkin = o("/"); } } haber(c).await; }
    #[zbus(signal)] async fn state_changed(e: &SignalEmitter<'_>, s: u32) -> zbus::Result<()>;
}
async fn haber(c: &Connection) { let _ = Nm::state_changed(&SignalEmitter::new(c, NM).unwrap(), 70).await; }
async fn kayit(c: &Connection, or: &Or, a: Ayar) -> String { let y = { let mut g = or.lock().unwrap(); g.no += 1; let y = format!("{NM}/Settings/{}", g.no); g.ayar.insert(y.clone(), a); y }; c.object_server().at(y.clone(), Kayit { y: y.clone(), or: or.clone() }).await.unwrap(); y }
async fn etkinlestir(c: &Connection, or: &Or, k: &str, a: &str) -> fdo::Result<OwnedObjectPath> {
    let (no, ay) = { let mut g = or.lock().unwrap(); g.no += 1; (g.no, g.ayar.get(k).map(|x| x.iter().map(|(b, m)| (b.clone(), m.iter().map(|(p, v)| (p.clone(), v.try_clone().unwrap())).collect())).collect::<Ayar>()).ok_or_else(|| fdo::Error::UnknownObject("yok".into()))?) };
    let e = format!("{NM}/ActiveConnection/{no}"); let ad = metin(&ay, "connection", "id"); let tur = metin(&ay, "connection", "type"); c.object_server().at(e.clone(), Etkin { ad: ad.clone(), kayit: o(k), durum: 1 }).await?; yaz(format!("baglaniyor {ad}"));
    let (c, or, e2, k, a) = (c.clone(), or.clone(), e.clone(), k.to_string(), a.to_string());
    std::thread::spawn(move || block_on(async {
        let s = c.object_server(); let bekle = |ms| std::thread::sleep(Duration::from_millis(ms)); let i = s.interface::<_, Etkin>(e2.as_str()).await.unwrap(); let wifi = tur == "802-11-wireless"; let ag = ssid(&ay);
        if wifi { let w = s.interface::<_, Aygit>(a.as_str()).await.unwrap(); { let mut g = w.get_mut().await; g.durum = 50; g.etkin = o(&e2); } } haber(&c).await; bekle(500);
        if ag == "Yavaş" { return; }
        let p = metin(&ay, "802-11-wireless-security", "psk"); let olmadi = wifi && ag != "Kafe" && p != "dogruparola";
        if olmadi {
            // Gerçek NetworkManager gibi: yeni parola için bağlantıyı başlatanın ajanına sorulur.
            let aj = or.lock().unwrap().ajan.clone(); if let Some(aj) = aj { let bos = Ayar::new(); let r = c.call_method(Some(aj.as_str()), "/org/freedesktop/NetworkManager/SecretAgent", Some("org.freedesktop.NetworkManager.SecretAgent"), "GetSecrets", &(bos, o(&k), "802-11-wireless-security", Vec::<String>::new(), 2u32)).await; yaz(format!("ajan {}", match r { Err(zbus::Error::MethodError(n, ..)) => n.to_string(), _ => "?".into() })); }
            let w = s.interface::<_, Aygit>(a.as_str()).await.unwrap(); { let mut g = w.get_mut().await; g.durum = 30; g.neden = 7; g.etkin = o("/"); } i.get_mut().await.durum = 4; haber(&c).await; let _ = s.remove::<Etkin, _>(e2.as_str()).await; return;
        }
        i.get_mut().await.durum = 2; if wifi { let w = s.interface::<_, Aygit>(a.as_str()).await.unwrap(); w.get_mut().await.durum = 100; let w = s.interface::<_, Kablosuz>(a.as_str()).await.unwrap(); w.get_mut().await.bagli = o(&format!("{NM}/AccessPoint/{}", match ag.as_str() { "Ev" => 1, "Kafe" => 2, _ => 9 })); } yaz(format!("baglandi {ad}")); haber(&c).await;
    })); Ok(o(&e))
}
struct Etkin { ad: String, kayit: OwnedObjectPath, durum: u32 }
#[interface(name = "org.freedesktop.NetworkManager.Connection.Active")]
impl Etkin { #[zbus(property)] fn id(&self) -> String { self.ad.clone() } #[zbus(property)] fn connection(&self) -> OwnedObjectPath { self.kayit.clone() } #[zbus(property)] fn state(&self) -> u32 { self.durum } }
struct Aygit { ad: String, tur: u32, durum: u32, neden: u32, etkin: OwnedObjectPath, ip: OwnedObjectPath }
#[interface(name = "org.freedesktop.NetworkManager.Device")]
impl Aygit {
    #[zbus(property)] fn interface(&self) -> String { self.ad.clone() } #[zbus(property)] fn device_type(&self) -> u32 { self.tur } #[zbus(property)] fn state(&self) -> u32 { self.durum } #[zbus(property)] fn state_reason(&self) -> (u32, u32) { (self.durum, self.neden) }
    #[zbus(property)] fn active_connection(&self) -> OwnedObjectPath { self.etkin.clone() } #[zbus(property, name = "Ip4Config")] fn ip4(&self) -> OwnedObjectPath { if self.durum == 100 { self.ip.clone() } else { o("/") } }
    async fn disconnect(&mut self, #[zbus(connection)] c: &Connection) { yaz(format!("birakildi {}", self.ad)); self.durum = 30; self.etkin = o("/"); let c = c.clone(); std::thread::spawn(move || block_on(haber(&c))); }
    async fn reapply(&self, _a: Ayar, _v: u64, _f: u32, #[zbus(connection)] c: &Connection) { yaz(format!("yeniden uygulandi {}", self.ad)); let c = c.clone(); std::thread::spawn(move || block_on(haber(&c))); }
}
struct Kablolu { takili: bool }
#[interface(name = "org.freedesktop.NetworkManager.Device.Wired")]
impl Kablolu { #[zbus(property)] fn carrier(&self) -> bool { self.takili } #[zbus(property)] fn speed(&self) -> u32 { if self.takili { 1000 } else { 0 } } }
struct Kablosuz { bagli: OwnedObjectPath }
#[interface(name = "org.freedesktop.NetworkManager.Device.Wireless")]
impl Kablosuz { #[zbus(property)] fn access_points(&self) -> Vec<OwnedObjectPath> { (1..=5).map(|i| o(&format!("{NM}/AccessPoint/{i}"))).collect() } #[zbus(property)] fn active_access_point(&self) -> OwnedObjectPath { self.bagli.clone() } #[zbus(property)] fn bitrate(&self) -> u32 { 866000 } #[zbus(property)] fn last_scan(&self) -> i64 { 1 } fn request_scan(&self, _o: HashMap<String, OwnedVariant>) { yaz("tarandi".into()); } }
struct Nokta { ad: &'static str, guc: u8, wpa: u32, f: u32 }
#[interface(name = "org.freedesktop.NetworkManager.AccessPoint")]
impl Nokta { #[zbus(property)] fn ssid(&self) -> Vec<u8> { self.ad.as_bytes().to_vec() } #[zbus(property)] fn strength(&self) -> u8 { self.guc } #[zbus(property)] fn flags(&self) -> u32 { u32::from(self.wpa != 0) } #[zbus(property)] fn wpa_flags(&self) -> u32 { 0 } #[zbus(property)] fn rsn_flags(&self) -> u32 { self.wpa } #[zbus(property)] fn frequency(&self) -> u32 { self.f } }
struct Ip4;
static DNS: std::sync::LazyLock<std::sync::Mutex<Vec<String>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(vec!["192.168.50.1".into()]));
#[interface(name = "org.freedesktop.NetworkManager.IP4Config")]
impl Ip4 { #[zbus(property)] fn gateway(&self) -> String { "192.168.50.1".into() } #[zbus(property)] fn address_data(&self) -> Vec<HashMap<String, OwnedVariant>> { vec![HashMap::from([("address".into(), d("192.168.50.7"))])] } #[zbus(property)] fn nameserver_data(&self) -> Vec<HashMap<String, OwnedVariant>> { DNS.lock().unwrap().iter().map(|x| HashMap::from([("address".into(), d(x.as_str()))])).collect() } }
struct Kayit { y: String, or: Or }
#[interface(name = "org.freedesktop.NetworkManager.Settings.Connection")]
impl Kayit {
    fn get_settings(&self) -> Ayar { let g = self.or.lock().unwrap(); g.ayar[&self.y].iter().map(|(b, m)| (b.clone(), m.iter().filter(|(k, _)| k.as_str() != "psk").map(|(k, v)| (k.clone(), v.try_clone().unwrap())).collect())).collect() }
    fn get_secrets(&self, b: String) -> Ayar { let g = self.or.lock().unwrap(); let p = metin(&g.ayar[&self.y], &b, "psk"); HashMap::from([(b, HashMap::from([("psk".to_string(), d(p))]))]) }
    async fn update(&self, a: Ayar, #[zbus(connection)] c: &Connection) { let dns = a.get("ipv4").and_then(|x| x.get("dns-data")).map(|v| Vec::<String>::try_from(v.try_clone().unwrap()).unwrap().join(",")).unwrap_or_default(); *DNS.lock().unwrap() = if dns.is_empty() { vec!["192.168.50.1".into()] } else { dns.split(',').map(String::from).collect() }; yaz(format!("guncellendi {} parola={} dns={dns} kendi={}", metin(&a, "connection", "id"), !metin(&a, "802-11-wireless-security", "psk").is_empty(), a["connection"].get("autoconnect").is_none_or(|v| bool::try_from(v).unwrap_or(true)))); self.or.lock().unwrap().ayar.insert(self.y.clone(), a); haber(c).await; }
    async fn delete(&self, #[zbus(connection)] c: &Connection) { let a = self.or.lock().unwrap().ayar.remove(&self.y).unwrap_or_default(); yaz(format!("silindi {}", metin(&a, "connection", "id"))); let (c, y) = (c.clone(), self.y.clone()); std::thread::spawn(move || block_on(async { let _ = c.object_server().remove::<Kayit, _>(y).await; haber(&c).await })); }
}
struct Ayarlar { or: Or }
#[interface(name = "org.freedesktop.NetworkManager.Settings")]
impl Ayarlar { fn list_connections(&self) -> Vec<OwnedObjectPath> { let mut l: Vec<_> = self.or.lock().unwrap().ayar.keys().cloned().collect(); l.sort(); l.iter().map(|x| o(x)).collect() } }
struct Ajanlar { or: Or }
#[interface(name = "org.freedesktop.NetworkManager.AgentManager")]
impl Ajanlar { fn register(&self, _k: String, #[zbus(header)] h: Header<'_>) { self.or.lock().unwrap().ajan = h.sender().map(|s| s.to_string()); } }

/* BlueZ */
struct Bagdas { acik: bool, tariyor: bool }
#[interface(name = "org.bluez.Adapter1")]
impl Bagdas {
    #[zbus(property)] fn powered(&self) -> bool { self.acik } #[zbus(property)] fn set_powered(&mut self, v: bool) { yaz(format!("bt guc {v}")); self.acik = v; } #[zbus(property)] fn discovering(&self) -> bool { self.tariyor }
    async fn start_discovery(&mut self, #[zbus(connection)] c: &Connection) { yaz("bt tarama basladi".into()); self.tariyor = true; let c = c.clone(); std::thread::spawn(move || block_on(async { std::thread::sleep(Duration::from_millis(400)); let s = c.object_server(); for (n, ad, sim) in [(3, "Yeni Klavye", "input-keyboard"), (4, "Bozuk Kutu", "audio-card")] { let _ = s.at(format!("/org/bluez/hci0/dev_{n}"), Cihaz { n, ad: ad.into(), simge: sim.into(), esli: false, bagli: false, guven: false }).await; } })); }
    fn stop_discovery(&mut self) { yaz("bt tarama bitti".into()); self.tariyor = false; }
    async fn remove_device(&self, y: OwnedObjectPath, #[zbus(connection)] c: &Connection) { yaz(format!("bt unutuldu {}", y.as_str())); let _ = c.object_server().remove::<Cihaz, _>(y.as_str()).await; }
}
struct Cihaz { n: u8, ad: String, simge: String, esli: bool, bagli: bool, guven: bool }
#[derive(Debug, zbus::DBusError)] #[zbus(prefix = "org.bluez.Error")] enum BH { #[zbus(error)] ZBus(zbus::Error), Failed(String), AuthenticationCanceled(String) }
static BAJAN: Mutex<Option<(String, String)>> = Mutex::new(None);
#[interface(name = "org.bluez.Device1")]
impl Cihaz {
    #[zbus(property)] fn address(&self) -> String { format!("AA:BB:CC:00:00:0{}", self.n) } #[zbus(property)] fn alias(&self) -> String { self.ad.clone() } #[zbus(property)] fn name(&self) -> String { self.ad.clone() } #[zbus(property)] fn icon(&self) -> String { self.simge.clone() }
    #[zbus(property)] fn paired(&self) -> bool { self.esli } #[zbus(property)] fn connected(&self) -> bool { self.bagli } #[zbus(property)] fn trusted(&self) -> bool { self.guven } #[zbus(property)] fn set_trusted(&mut self, v: bool) { self.guven = v; } #[zbus(property, name = "RSSI")] fn rssi(&self) -> i16 { -50 - self.n as i16 }
    fn connect(&mut self) -> Result<(), BH> { yaz(format!("bt baglan {}", self.n)); if self.n == 2 { return Err(BH::Failed("br-connection-page-timeout".into())); } self.bagli = true; Ok(()) }
    fn disconnect(&mut self) { yaz(format!("bt kes {}", self.n)); self.bagli = false; }
    fn cancel_pairing(&self) { yaz("bt eslesme iptal".into()); }
    async fn pair(&mut self, #[zbus(connection)] c: &Connection) -> Result<(), BH> {
        let (k, y) = BAJAN.lock().unwrap().clone().ok_or_else(|| BH::Failed("ajan yok".into()))?; let r = c.call_method(Some(k.as_str()), y.as_str(), Some("org.bluez.Agent1"), "RequestConfirmation", &(o(&format!("/org/bluez/hci0/dev_{}", self.n)), 7042u32)).await;
        match r { Ok(_) => { self.esli = true; yaz(format!("bt eslesti {}", self.n)); Ok(()) } Err(h) => { yaz(format!("bt reddedildi {h}")); Err(BH::AuthenticationCanceled(String::new())) } }
    }
}
struct Sarj(u8);
#[interface(name = "org.bluez.Battery1")]
impl Sarj { #[zbus(property)] fn percentage(&self) -> u8 { self.0 } #[zbus(property)] fn set_percentage(&mut self, v: u8) { self.0 = v; } }
struct BAjan;
#[interface(name = "org.bluez.AgentManager1")]
impl BAjan { fn register_agent(&self, y: OwnedObjectPath, _k: String, #[zbus(header)] h: Header<'_>) { *BAJAN.lock().unwrap() = Some((h.sender().unwrap().to_string(), y.to_string())); } }

fn main() {
    let or: Or = Default::default();
    let (c, e) = block_on(async {
        let c = Builder::system().build().await.unwrap(); let s = c.object_server(); let bos = || o("/");
        s.at("/org/freedesktop", ObjectManager).await.unwrap(); s.at("/", ObjectManager).await.unwrap();
        s.at(NM, Nm { wifi: true, or: or.clone() }).await.unwrap(); s.at(format!("{NM}/Settings"), Ayarlar { or: or.clone() }).await.unwrap(); s.at(format!("{NM}/AgentManager"), Ajanlar { or: or.clone() }).await.unwrap(); s.at(format!("{NM}/IP4Config/1"), Ip4).await.unwrap();
        for (i, (ad, guc, wpa, f)) in [("Ev", 82u8, 0x188u32, 5180u32), ("Kafe", 60, 0, 2437), ("Ev", 95, 0x188, 2412), ("Kurum", 40, 0x288, 5200), ("Yavaş", 30, 0x488, 5975)].into_iter().enumerate() { s.at(format!("{NM}/AccessPoint/{}", i + 1), Nokta { ad, guc, wpa, f }).await.unwrap(); }
        let k = |ad: &str, tur: &str| HashMap::from([("connection".to_string(), HashMap::from([("id".to_string(), d(ad.to_string())), ("type".into(), d(tur.to_string())), ("timestamp".into(), d(1798000000u64))])), ("ipv4".into(), HashMap::from([("method".to_string(), d("auto"))]))]);
        let kb = kayit(&c, &or, k("Kablolu", "802-3-ethernet")).await; let mut eski = k("Yazlık", "802-11-wireless"); eski.insert("802-11-wireless".into(), HashMap::from([("ssid".to_string(), d("Yazlık;1".as_bytes().to_vec()))])); eski.insert("802-11-wireless-security".into(), HashMap::from([("key-mgmt".to_string(), d("wpa-psk")), ("psk".into(), d("gizli:parola"))])); kayit(&c, &or, eski).await; kayit(&c, &or, k("İş VPN", "wireguard")).await;
        let e = format!("{NM}/ActiveConnection/900"); s.at(e.clone(), Etkin { ad: "Kablolu".into(), kayit: o(&kb), durum: 2 }).await.unwrap();
        let y = format!("{NM}/Devices/2"); s.at(y.clone(), Aygit { ad: "enp0".into(), tur: 1, durum: 100, neden: 0, etkin: o(&e), ip: o(&format!("{NM}/IP4Config/1")) }).await.unwrap(); s.at(y, Kablolu { takili: true }).await.unwrap();
        let y = format!("{NM}/Devices/3"); s.at(y.clone(), Aygit { ad: "wlan0".into(), tur: 2, durum: 30, neden: 0, etkin: bos(), ip: o(&format!("{NM}/IP4Config/1")) }).await.unwrap(); s.at(y, Kablosuz { bagli: bos() }).await.unwrap();
        s.at("/org/bluez", BAjan).await.unwrap(); s.at("/org/bluez/hci0", Bagdas { acik: true, tariyor: false }).await.unwrap();
        for (n, ad, sim, b) in [(1, "Kulaklık", "audio-headphones", true), (2, "Hoparlör", "audio-speakers", false)] { s.at(format!("/org/bluez/hci0/dev_{n}"), Cihaz { n, ad: ad.into(), simge: sim.into(), esli: true, bagli: b, guven: true }).await.unwrap(); }
        s.at("/org/bluez/hci0/dev_1", Sarj(64)).await.unwrap(); c.request_name("org.freedesktop.NetworkManager").await.unwrap(); c.request_name("org.bluez").await.unwrap(); yaz("hazir".into()); (c.clone(), e)
    });
    // Emir beklerken veri yolu işlemeye devam etsin diye okuma async dışında durur.
        for l in std::io::stdin().lines().map_while(Result::ok) { block_on(async { let s = c.object_server(); let p: Vec<&str> = l.split_whitespace().collect(); match p[..] {
            ["kablo", v] => { let y = format!("{NM}/Devices/2"); s.interface::<_, Kablolu>(y.as_str()).await.unwrap().get_mut().await.takili = v == "1"; { let i = s.interface::<_, Aygit>(y.as_str()).await.unwrap(); let mut g = i.get_mut().await; g.durum = if v == "1" { 100 } else { 20 }; g.etkin = if v == "1" { o(&e) } else { o("/") }; } haber(&c).await; }
            ["sarj", v] => { let i = s.interface::<_, Sarj>("/org/bluez/hci0/dev_1").await.unwrap(); { i.get_mut().await.0 = v.parse().unwrap(); } let g = i.get().await; let _ = g.percentage_changed(i.signal_emitter()).await; }
            _ => {} } }) }
}

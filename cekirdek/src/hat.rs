//! D-Bus. Cevaplar düz JSON'a çevrilir; geri kalan kod D-Bus türü bilmez.
use serde_json::{Map, Value, json};
use std::{collections::HashMap, sync::OnceLock, time::Duration};
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, block_on, connection::{Builder, Connection}};

pub type Nesneler = Map<String, Value>;
pub fn json_yap(v: &zbus::Variant) -> Value {
    use zbus::Variant as Z;
    match v {
        Z::U8(x) => json!(x), Z::Bool(x) => json!(x), Z::I16(x) => json!(x), Z::U16(x) => json!(x), Z::I32(x) => json!(x), Z::U32(x) => json!(x), Z::I64(x) => json!(x), Z::U64(x) => json!(x), Z::F64(x) => json!(x),
        Z::Str(x) => json!(x.as_str()), Z::Signature(x) => json!(x.to_string()), Z::ObjectPath(x) => json!(x.as_str()), Z::Variant(x) => json_yap(x),
        Z::Array(x) => Value::Array(x.iter().map(json_yap).collect()), Z::Structure(x) => Value::Array(x.fields().iter().map(json_yap).collect()),
        Z::Dict(d) => Value::Object(d.iter().map(|(k, v)| (match json_yap(k) { Value::String(s) => s, o => o.to_string() }, json_yap(v))).collect()),
        _ => Value::Null,
    }
}
fn sistem() -> Result<Connection, String> {
    static H: OnceLock<Connection> = OnceLock::new();
    if let Some(c) = H.get() { return Ok(c.clone()); }
    let c = block_on(Builder::system().method_timeout(Duration::from_secs(60)).build()).map_err(|_| "Sistem veri yoluna bağlanılamadı.".to_string())?;
    Ok(H.get_or_init(|| c).clone())
}
pub fn hat() -> Result<Connection, String> { sistem() }
/// Hatanın D-Bus adı ve metni
#[derive(Debug, Clone)] pub struct Hata { pub ad: String, pub metin: String }
impl From<Hata> for String { fn from(h: Hata) -> String { h.metin } }
impl From<String> for Hata { fn from(m: String) -> Hata { Hata { ad: String::new(), metin: m } } }
pub fn cagir<A: serde::Serialize + zbus::DynamicType>(kim: &str, yol: &str, arayuz: &str, ad: &str, a: &A) -> Result<Value, Hata> {
    let c = sistem()?;
    match block_on(c.call_method(Some(kim), yol, Some(arayuz), ad, a)) {
        Ok(m) => { let g = m.body(); if g.signature().to_string().is_empty() { return Ok(Value::Null); } let s: zbus::Structure = g.deserialize().map_err(|h| Hata { ad: "coz".into(), metin: h.to_string() })?; let mut l: Vec<Value> = s.fields().iter().map(json_yap).collect(); Ok(if l.len() == 1 { l.remove(0) } else { Value::Array(l) }) }
        Err(zbus::Error::MethodError(n, m, _)) => Err(Hata { ad: n.to_string(), metin: m.unwrap_or_default() }),
        // zbus standart hataları (ServiceUnknown, UnknownObject …) ayrı bir türle verir.
        Err(zbus::Error::FDO(h)) => { use zbus::DBusError; Err(Hata { ad: h.name().to_string(), metin: h.description().unwrap_or_default().to_string() }) }
        Err(h) => Err(Hata { ad: "baglanti".into(), metin: h.to_string() }),
    }
}
pub fn nesneler(kim: &str, kok: &str) -> Result<Nesneler, Hata> { match cagir(kim, kok, "org.freedesktop.DBus.ObjectManager", "GetManagedObjects", &())? { Value::Object(m) => Ok(m), _ => Ok(Map::new()) } }
pub fn ozellik(kim: &str, yol: &str, arayuz: &str, ad: &str) -> Result<Value, Hata> { cagir(kim, yol, "org.freedesktop.DBus.Properties", "Get", &(arayuz, ad)) }
pub fn yaz<'a>(kim: &str, yol: &str, arayuz: &str, ad: &str, v: impl Into<zbus::Variant<'a>>) -> Result<(), Hata> { cagir(kim, yol, "org.freedesktop.DBus.Properties", "Set", &(arayuz, ad, v.into())).map(|_| ()) }
pub fn yol(s: &str) -> Result<OwnedObjectPath, Hata> { ObjectPath::try_from(s.to_string()).map(Into::into).map_err(|_| Hata { ad: "yol".into(), metin: "Geçersiz nesne.".into() }) }
pub type Ayarlar = HashMap<String, HashMap<String, OwnedVariant>>;
pub fn d<'a>(v: impl Into<zbus::Variant<'a>>) -> OwnedVariant { v.into().try_to_owned().expect("dosya tanıtıcısı yok") }
/// Ağ ya da Bluetooth'ta bir şey değişince `f` çağrılır. Dönmez; kendi iş parçacığında çalıştırılır.
pub fn dinle(f: impl Fn(&'static str)) -> Result<(), String> {
    use zbus::{MatchRule, MessageStream, export::futures_core::Stream, message::Type};
    let c = sistem()?; let ac = |k: &'static str| -> Result<MessageStream, String> { let r = MatchRule::builder().msg_type(Type::Signal).sender(k).build().map_err(|h| h.to_string())?; block_on(MessageStream::for_match_rule(r, &c, std::num::NonZeroUsize::new(512))).map_err(|h| h.to_string()) };
    let (mut a, mut b) = (ac("org.freedesktop.NetworkManager")?, ac("org.bluez")?);
    loop {
        let k = block_on(std::future::poll_fn(|cx| {
            use std::{pin::Pin, task::Poll};
            if let Poll::Ready(m) = Pin::new(&mut a).poll_next(cx) { return Poll::Ready(m.map(|_| "ag")); }
            if let Poll::Ready(m) = Pin::new(&mut b).poll_next(cx) { return Poll::Ready(m.map(|_| "bt")); }
            Poll::Pending
        }));
        match k { Some(k) => f(k), None => return Err("Sistem veri yolu kapandı.".into()) }
    }
}

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
fn ev() -> PathBuf { std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default() }
pub fn klasor() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| ev().join(".config")) }
pub fn veri() -> PathBuf { std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| ev().join(".local/share")) }
/// İndirilenler klasörü
pub fn indirilen() -> PathBuf { fs::read_to_string(klasor().join("user-dirs.dirs")).ok().and_then(|s| s.lines().find_map(|l| Some(l.strip_prefix("XDG_DOWNLOAD_DIR=")?.trim_matches('"').to_string()))).map(|s| match s.strip_prefix("$HOME") { Some(k) => ev().join(k.trim_start_matches('/')), None => s.into() }).unwrap_or_else(|| ev().join("Downloads")) }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayar { pub ts_kopma: bool, pub ts_al: bool, pub izlenen: Vec<String> }
impl Default for Ayar { fn default() -> Self { Ayar { ts_kopma: true, ts_al: false, izlenen: vec![] } } }
fn yer() -> PathBuf { klasor().join("beacon/ayarlar.json") }
pub fn oku() -> Ayar { fs::read_to_string(yer()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default() }
pub fn yaz(a: &Ayar) -> Result<(), String> { let y = yer(); let g = y.with_extension("yeni"); fs::create_dir_all(y.parent().unwrap()).and_then(|_| fs::write(&g, serde_json::to_string_pretty(a).unwrap())).and_then(|_| fs::rename(g, y)).map_err(|h| format!("Ayar kaydedilemedi: {h}")) }

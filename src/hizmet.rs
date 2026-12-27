//! Sayaç hizmetinin kurulumu. Parolayı Plasma'nın kendi penceresi sorar; Beacon görmez.
use std::{path::PathBuf, process::Command};
pub fn kaynak() -> Option<PathBuf> { let b = std::env::current_exe().ok()?; let k = b.parent()?; [k.join("../lib/beacon"), k.join("../lib")].into_iter().find(|y| y.join("beacon-hizmet").is_file() && y.join("beacon-hizmet.service").is_file()).and_then(|y| y.canonicalize().ok()) }
fn yetkili(betik: &str, a: &[&str]) -> Result<(), String> {
    let o = Command::new("pkexec").args(["/bin/sh", "-c", betik, "beacon"]).args(a).output().map_err(|_| "pkexec bulunamadı (polkit).")?;
    match o.status.code() { Some(0) => Ok(()), Some(126) => Err("Vazgeçildi.".into()), Some(127) => Err("Yetki alınamadı.".into()), _ => Err(format!("Olmadı: {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("bilinmeyen hata"))) }
}
pub fn kur() -> Result<(), String> {
    if !std::path::Path::new("/usr/bin/nft").exists() { return Err("nftables kurulu değil. Önce şunu çalıştır: sudo pacman -S nftables".into()); }
    let k = kaynak().ok_or("Hizmet dosyaları bulunamadı. kur.sh'yi yeniden çalıştır.")?;
    yetkili("set -e; install -Dm755 \"$1/beacon-hizmet\" /usr/local/lib/beacon/beacon-hizmet; install -Dm644 \"$1/beacon-hizmet.service\" /etc/systemd/system/beacon-hizmet.service; systemctl daemon-reload; systemctl enable beacon-hizmet; systemctl restart beacon-hizmet; sleep 1; systemctl is-active beacon-hizmet >/dev/null", &[&k.to_string_lossy()])
}
pub fn kaldir() -> Result<(), String> { yetkili("systemctl disable --now beacon-hizmet 2>/dev/null; rm -f /etc/systemd/system/beacon-hizmet.service /usr/local/lib/beacon/beacon-hizmet; rmdir /usr/local/lib/beacon 2>/dev/null; rm -rf /var/lib/beacon; systemctl daemon-reload", &[]) }

//! Pencere bir tane olur; ikinci kez açılınca var olan öne gelir.
use std::{fs, io::{BufRead, BufReader, Write}, os::unix::net::{UnixListener, UnixStream}, path::PathBuf, time::Duration};
fn yer() -> PathBuf { std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| "/tmp".into()).join("beacon.sock") }
pub fn cagir(jeton: &str, bolum: &str) -> bool { UnixStream::connect(yer()).and_then(|mut s| writeln!(s, "{jeton} {bolum}")).is_ok() }
pub fn dinle(f: impl Fn(String, String) + Send + 'static) { if UnixStream::connect(yer()).is_ok() { return; } let _ = fs::remove_file(yer()); if let Ok(l) = UnixListener::bind(yer()) { std::thread::spawn(move || for s in l.incoming().flatten() { let _ = s.set_read_timeout(Some(Duration::from_millis(500))); let mut t = String::new(); if BufReader::new(s).read_line(&mut t).is_ok() && let Some((j, b)) = t.trim_end_matches('\n').split_once(' ') { f(j.into(), b.into()); } }); } }
pub fn birak() { let _ = fs::remove_file(yer()); }

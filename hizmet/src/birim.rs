//! systemd birim adından program kimliği. Plasma her programı kendi cgroup'unda açar.
fn cozul(s: &str) -> String {
    let (mut o, mut r) = (vec![], s.as_bytes());
    while let [b, k @ ..] = r {
        if *b == b'\\' && k.len() > 2 && k[0] == b'x' && let Ok(h) = u8::from_str_radix(&String::from_utf8_lossy(&k[1..3]), 16) { o.push(h); r = &k[3..]; continue; }
        o.push(*b); r = k;
    }
    String::from_utf8_lossy(&o).into_owned()
}
/// Her açılışta değişen kısım (süreç numarası, rastgele kimlik) atılır; aynı program hep aynı anahtarı verir.
pub fn anahtar(birim: &str) -> Option<String> {
    let (s, tur) = birim.rsplit_once('.')?; if !matches!(tur, "service" | "scope" | "slice") { return None; }
    let s = cozul(s);
    let a = match s.strip_prefix("app-") {
        Some(a) => { let a = a.strip_prefix("flatpak-").unwrap_or(a).split('@').next().unwrap_or(a); match a.rsplit_once('-') { Some((x, n)) if tur == "scope" && !x.is_empty() && n.chars().all(|c| c.is_ascii_hexdigit()) => x.to_string(), _ => a.to_string() } }
        // D-Bus'ın açtıkları: dbus-:1.2-org.ornek.Ad@0.service
        None if s.starts_with("dbus-") => s.split('@').next().unwrap_or(&s).splitn(3, '-').nth(2)?.to_string(),
        None if s.starts_with("tmux-spawn-") => "tmux".into(), None if s.starts_with("run-") => "run".into(),
        None => s.split('@').next().unwrap_or(&s).to_string(),
    };
    let a = if let Some(k) = a.strip_prefix("dbus-") { k.split_once('-').map_or(k, |x| x.1).to_string() } else { a };
    (!a.is_empty() && a.len() < 200 && !a.chars().any(char::is_control)).then_some(a)
}
/// cgroup yolundan (sahibi, program). Sahibi olmayan sistem hizmetidir.
pub fn yol(y: &str) -> Option<(Option<u32>, String)> {
    let p: Vec<&str> = y.trim_matches('/').split('/').collect();
    match p[..] {
        ["system.slice", b, ..] => Some((None, anahtar(b)?)),
        ["user.slice", d, h, _, b, ..] => { let u: u32 = d.strip_prefix("user-")?.strip_suffix(".slice")?.parse().ok()?; (h == format!("user@{u}.service")).then_some(())?; Some((Some(u), anahtar(b)?)) }
        _ => None,
    }
}
#[cfg(test)] mod t {
    use super::*;
    #[test] fn anahtarlar() {
        for (b, a) in [("app-rigel@9de5f9a94f644b2ab3b0a55f8dd1aa3a.service", "rigel"), ("app-com.anthropic.Claude-4782.scope", "com.anthropic.Claude"), ("app-com.anthropic.Claude.slice", "com.anthropic.Claude"), ("app-flatpak-com.spotify.Client-12345.scope", "com.spotify.Client"),
            ("app-arch\\x2dupdate\\x2dtray@autostart.service", "arch-update-tray"), ("dbus-:1.2-org.kde.kwalletd6@0.service", "org.kde.kwalletd6"), ("app-dbus\\x2d:1.2\\x2dorg.kde.KSplash.slice", "org.kde.KSplash"), ("asistan-ana.service", "asistan-ana"), ("tmux-spawn-b69fa30c-dea7.scope", "tmux")] { assert_eq!(anahtar(b).as_deref(), Some(a), "{b}"); }
        for b in ["cgroup.procs", "app-.scope", "x", "app-a\\x0ab.service"] { assert_eq!(anahtar(b), None, "{b}"); }
    }
    #[test] fn yollar() {
        assert_eq!(yol("system.slice/tailscaled.service"), Some((None, "tailscaled".into())));
        assert_eq!(yol("/user.slice/user-1000.slice/user@1000.service/app.slice/app-steam-99.scope/x"), Some((Some(1000), "steam".into())));
        for y in ["user.slice/user-1000.slice/user@1001.service/app.slice/a.scope", "user.slice/user-1000.slice", "init.scope", "user.slice/user-1000.slice/user@1000.service/app.slice"] { assert_eq!(yol(y), None, "{y}"); }
    }
}

//! Sayaçları çekirdekten doğrudan okur. `nft list` her kayıt için bütün cgroup ağacını gezip ad arar: 60 programda çeyrek saniye işlemci harcar.
//! Burada ad aranmaz, cgroup numarası olduğu gibi alınır; okuma bir milisaniyenin altında kalır.
use crate::nft::Okuma;
use std::{io, mem, os::fd::{AsRawFd, FromRawFd, OwnedFd}};

const KUMELER: [&str; 4] = ["p_gelen", "p_giden", "s_gelen", "s_giden"];
const NFT: u16 = 10 << 8; const INET: u8 = 1;
const ELEMAN: (u16, u16) = (NFT | 12, NFT | 13); const NESNE: (u16, u16) = (NFT | 18, NFT | 19); // (yanıt, istek)

fn alan(t: u16, v: &str) -> Vec<u8> { let n = 4 + v.len() + 1; let mut o = Vec::with_capacity(n + 3); o.extend((n as u16).to_ne_bytes()); o.extend(t.to_ne_bytes()); o.extend(v.as_bytes()); o.push(0); o.resize(n.next_multiple_of(4), 0); o }
/// Alanlar: (tür, içerik). Bozuk uzunlukta durur.
fn alanlar(mut b: &[u8]) -> impl Iterator<Item = (u16, &[u8])> {
    std::iter::from_fn(move || {
        let n = u16::from_ne_bytes(b.get(..2)?.try_into().ok()?) as usize; let t = u16::from_ne_bytes(b.get(2..4)?.try_into().ok()?) & 0x3fff;
        let v = b.get(4..n)?; b = b.get(n.next_multiple_of(4)..).unwrap_or(&[]); Some((t, v))
    })
}
fn bul(b: &[u8], t: u16) -> Option<&[u8]> { alanlar(b).find(|x| x.0 == t).map(|x| x.1) }
fn metin(b: &[u8]) -> &str { std::str::from_utf8(b.strip_suffix(&[0]).unwrap_or(b)).unwrap_or("") }
fn bayt(b: &[u8]) -> Option<u64> { Some(u64::from_be_bytes(bul(b, 1)?.try_into().ok()?)) }
/// Bir küme elemanı: (cgroup numarası, bayt)
fn eleman(e: &[u8]) -> Option<(u64, u64)> {
    let no = u64::from_ne_bytes(bul(bul(e, 1)?, 1)?.try_into().ok()?);
    let ifade = |x: &[u8]| (metin(bul(x, 1)?) == "counter").then(|| bayt(bul(x, 2)?)).flatten();
    let n = bul(e, 7).and_then(ifade).or_else(|| alanlar(bul(e, 11)?).find_map(|x| ifade(x.1)))?; Some((no, n))
}

struct Hat { fd: OwnedFd, sira: u32, tampon: Vec<u8> }
impl Hat {
    fn yeni() -> io::Result<Self> {
        let fd = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_NETFILTER) }; if fd < 0 { return Err(io::Error::last_os_error()); }
        let fd = unsafe { OwnedFd::from_raw_fd(fd) }; let t = libc::timeval { tv_sec: 2, tv_usec: 0 };
        unsafe { libc::setsockopt(fd.as_raw_fd(), libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&raw const t).cast(), mem::size_of_val(&t) as u32); }
        Ok(Hat { fd, sira: 0, tampon: vec![0; 1 << 16] })
    }
    /// Döküm ister, her yanıtın alanlarını `f`'ye verir. Okurken tablo değiştiyse `Interrupted` döner.
    fn dok(&mut self, tur: (u16, u16), govde: &[u8], mut f: impl FnMut(&[u8])) -> io::Result<()> {
        self.sira += 1; let n = 20 + govde.len(); let mut m = Vec::with_capacity(n);
        m.extend((n as u32).to_ne_bytes()); m.extend(tur.1.to_ne_bytes()); m.extend(((libc::NLM_F_REQUEST | libc::NLM_F_DUMP) as u16).to_ne_bytes()); m.extend(self.sira.to_ne_bytes()); m.extend([0; 4]); m.extend([INET, 0, 0, 0]); m.extend(govde);
        if unsafe { libc::send(self.fd.as_raw_fd(), m.as_ptr().cast(), m.len(), 0) } != m.len() as isize { return Err(io::Error::last_os_error()); }
        let (bozuk, mut kesik) = (|| io::Error::from(io::ErrorKind::InvalidData), false);
        loop {
            let n = unsafe { libc::recv(self.fd.as_raw_fd(), self.tampon.as_mut_ptr().cast(), self.tampon.len(), libc::MSG_TRUNC) }; if n < 0 { return Err(io::Error::last_os_error()); }
            let mut b = self.tampon.get(..n as usize).ok_or_else(bozuk)?;
            while b.len() >= 16 {
                let s = |a: usize| u32::from_ne_bytes([b[a], b[a + 1], b[a + 2], b[a + 3]]); let (n, t, bayrak) = (s(0) as usize, u16::from_ne_bytes([b[4], b[5]]), u16::from_ne_bytes([b[6], b[7]]));
                let g = b.get(16..n).ok_or_else(bozuk)?; let bizim = s(8) == self.sira; b = b.get(n.next_multiple_of(4)..).unwrap_or(&[]); if !bizim { continue; }
                kesik |= bayrak & libc::NLM_F_DUMP_INTR as u16 != 0;
                if t == libc::NLMSG_ERROR as u16 || t == libc::NLMSG_DONE as u16 {
                    let h = g.get(..4).map_or(0, |x| i32::from_ne_bytes([x[0], x[1], x[2], x[3]])); if h < 0 { return Err(io::Error::from_raw_os_error(-h)); }
                    return if kesik { Err(io::ErrorKind::Interrupted.into()) } else { Ok(()) };
                }
                if t == tur.0 { f(g.get(4..).ok_or_else(bozuk)?); }
            }
        }
    }
}
fn dene() -> io::Result<Okuma> {
    let (mut h, mut o) = (Hat::yeni()?, Okuma::default());
    h.dok(NESNE, &alan(1, "beacon"), |a| if bul(a, 1).map(metin) == Some("beacon") && let (Some(ad), Some(n)) = (bul(a, 2).map(metin), bul(a, 4).and_then(bayt)) { o.sayac.insert(ad.into(), n); })?;
    for k in KUMELER { h.dok(ELEMAN, &[alan(1, "beacon"), alan(2, k)].concat(), |a| for (_, e) in bul(a, 3).into_iter().flat_map(alanlar) { if let Some((no, n)) = eleman(e) { o.kume.insert((k.into(), no), n); } })?; }
    Ok(o)
}
pub fn oku() -> io::Result<Okuma> { let mut s = dene(); for _ in 0..4 { if !matches!(&s, Err(h) if h.kind() == io::ErrorKind::Interrupted) { break; } s = dene(); } s }

#[cfg(test)] mod t {
    use super::*;
    fn a(t: u16, v: &[u8]) -> Vec<u8> { let n = 4 + v.len(); let mut o = [(n as u16).to_ne_bytes(), t.to_ne_bytes()].concat(); o.extend(v); o.resize(n.next_multiple_of(4), 0); o }
    #[test] fn eleman_cozulur() {
        let sayac = [a(1, b"counter\0"), a(2, &[a(1, &700u64.to_be_bytes()), a(2, &3u64.to_be_bytes())].concat())].concat(); let no = a(1, &a(1, &42u64.to_ne_bytes()));
        assert_eq!(eleman(&[no.clone(), a(7, &sayac)].concat()), Some((42, 700)), "tek ifade");
        let baska = [a(1, b"last\0"), a(2, &[])].concat(); assert_eq!(eleman(&[no.clone(), a(11, &[a(1, &baska), a(1, &sayac)].concat())].concat()), Some((42, 700)), "ifade listesi");
        assert_eq!(eleman(&no), None);
    }
    #[test] fn bozuk_alan_durdurur() { for b in [&[][..], &[3], &[0, 0, 1, 0], &[255, 255, 1, 0, 9], &[2, 0, 1, 0, 0, 0, 0, 0]] { assert_eq!(alanlar(b).count(), 0, "{b:?}"); } assert_eq!(alan(1, "beacon").len(), 12); }
}

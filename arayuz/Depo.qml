pragma Singleton
import QtQuick
import beacon

QtObject {
    id: d
    property int no: 0
    property var bekleyen: ({})
    property var trafik: null
    property var ag: null
    property var bt: null
    property var ts: null
    property string agHata
    property string btHata
    property var gecmis: []         // son 90 ölçüm: [inen, çıkan]
    property int gecmisNo: 0
    signal hata(string m)
    signal bilgi(string m)
    signal adim(var v)
    signal es(var v)
    signal one(var v)
    /// Cevap gelince `f(veri)` çağrılır. Hata `h(metin)` ile, verilmediyse bildirimle söylenir.
    function iste(i, f, h) { const n = ++no; bekleyen[n] = [f, h]; Arka.iste(n, JSON.stringify(i)) }
    property Connections _c: Connections {
        target: Arka
        function onCevap(n, v) { const b = d.bekleyen[n] ?? []; delete d.bekleyen[n]; let o = null; try { o = JSON.parse(v) } catch (e) {} if (o?.hata) { if (b[1]) b[1](o.hata); else d.hata(o.hata) } else if (b[0]) b[0](o) }
        function onOlay(t, v) { const o = JSON.parse(v); if (t === "adim") d.adim(o); else if (t === "es") d.es(o); else if (t === "one") d.one(o); else if (o === "ag") d.agOku(); else d.btOku() }
    }
    property bool _t: false
    function trafikOku() { if (_t) return; _t = true; iste({ k: "trafik" }, v => { _t = false; trafik = v; if (!v.ilk) { const l = gecmis; l.push(v.hiz); if (l.length > 90) l.shift(); gecmis = l; gecmisNo++ } }, () => _t = false) }
    function agOku() { iste({ k: "ag" }, v => { ag = v; agHata = "" }, m => agHata = m) }
    function btOku() { iste({ k: "bt" }, v => { bt = v; btHata = "" }, m => btHata = m) }
    function tsOku() { iste({ k: "ts" }, v => ts = v) }
    /// Satırların sırası. Değişmediyse aynı dizi döner, satırlar yeniden kurulmaz. `tut` doğruysa eldekilerin yeri oynamaz, yeniler sona eklenir.
    function sira(eski, yeni, tut) { let l = yeni; if (tut) { const k = eski.filter(a => yeni.includes(a)); l = k.concat(yeni.filter(a => !k.includes(a))) } return l.length === eski.length && l.every((a, i) => a === eski[i]) ? eski : l }
    function s1(x) { return x.toLocaleString(Qt.locale("tr"), "f", 1) }
    function boyut(b) { return b < 1000 ? "0 KB" : b < 1e6 ? Math.round(b / 1e3) + " KB" : b < 1e7 ? s1(b / 1e6) + " MB" : b < 1e9 ? Math.round(b / 1e6) + " MB" : s1(b / 1e9) + " GB" }
    function hiz(b) { return boyut(b) + "/sn" }
    function gunAdi(g) { const t = new Date(g + "T12:00:00"), tr = Qt.locale("tr"), f = Math.round((new Date().setHours(12, 0, 0, 0) - t) / 864e5); return f === 0 ? "Bugün" : f === 1 ? "Dün" : t.toLocaleDateString(tr, "d MMMM dddd") }
    function gecen(t) {
        if (!t) return ""; const s = Date.now() / 1000 - t
        return s < 90 ? "az önce" : s < 3600 ? Math.round(s / 60) + " dakika önce" : s < 86400 ? Math.round(s / 3600) + " saat önce" : Math.round(s / 86400) + " gün önce"
    }
}

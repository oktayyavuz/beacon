import QtQuick
import QtQuick.Shapes

/* Son bir buçuk dakikanın hızı. İnen dolu, çıkan çizgi. */
Item {
    id: g
    property var veri: Depo.gecmis
    property int no: Depo.gecmisNo
    readonly property real tepe: { no; let m = 100000; for (const v of veri) m = Math.max(m, v[0], v[1]); const b = Math.pow(10, Math.floor(Math.log10(m))); return (m <= 2 * b ? 2 : m <= 5 * b ? 5 : 10) * b }
    function noktalar(i, kapali) { no; const n = veri.length; if (n < 2) return []; const a = width / 89, l = veri.map((v, j) => Qt.point(width - (n - 1 - j) * a, height - 1 - v[i] / tepe * (height - 8))); return kapali ? [Qt.point(l[0].x, height)].concat(l, [Qt.point(width, height), Qt.point(l[0].x, height)]) : l }
    Rectangle { width: parent.width; height: 1; y: parent.height - 1; color: Tema.cizgi }
    Rectangle { width: parent.width; height: 1; y: 7; color: Tema.cizgi }
    Yazi { anchors.right: parent.right; y: 12; text: Depo.hiz(g.tepe); color: Tema.soluk; font.pixelSize: 12; z: 2 }
    Shape {
        anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
        ShapePath { strokeWidth: -1; fillColor: "#3df5b301"; PathPolyline { path: g.noktalar(0, true) } }
        ShapePath { strokeWidth: 2; strokeColor: Tema.vurgu; fillColor: "transparent"; joinStyle: ShapePath.RoundJoin; PathPolyline { path: g.noktalar(0, false) } }
        ShapePath { strokeWidth: 2; strokeColor: Tema.cikan; fillColor: "transparent"; joinStyle: ShapePath.RoundJoin; PathPolyline { path: g.noktalar(1, false) } }
    }
}

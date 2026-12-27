pragma Singleton
import QtQuick
import org.kde.kirigami.platform as Platform

QtObject {
    readonly property color zemin: "#111013"
    readonly property color yan: "#18171b"
    readonly property color kutu: "#1b1a1f"
    readonly property color ust: "#27252c"
    readonly property color cizgi: "#2d2b33"
    readonly property color yazi: "#f5f4f1"
    readonly property color soluk: "#aca8a3"
    readonly property color vurgu: "#f5b301"
    readonly property color koyu: "#231700"
    readonly property color cikan: "#76b7e0"
    readonly property color iyi: "#7ed08a"
    readonly property color hata: "#ff8f80"
    readonly property bool duragan: Platform.Units.longDuration <= 1
    property list<FontLoader> _yazilar: [
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_500Medium.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_600SemiBold.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_700Bold.ttf") }
    ]
}

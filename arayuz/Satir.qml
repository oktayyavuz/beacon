import QtQuick
import org.kde.kirigami as Kirigami

/* Menü satırı. */
Rectangle {
    id: s
    property string ad
    property string alt
    property string simge
    signal tiklandi
    width: parent.width; height: alt ? 54 : 42; radius: 8; color: f.containsMouse ? "#1fffffff" : "transparent"
    Accessible.role: Accessible.MenuItem; Accessible.name: ad; Accessible.onPressAction: tiklandi()
    Kirigami.Icon { id: i; x: 12; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: s.simge }
    Column { anchors { left: i.right; leftMargin: 12; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } spacing: 2; Yazi { width: parent.width; text: s.ad; font.pixelSize: 15; elide: Text.ElideMiddle } Yazi { visible: s.alt !== ""; width: parent.width; text: s.alt; color: Tema.soluk; font.pixelSize: 13 } }
    MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: s.tiklandi() }
}

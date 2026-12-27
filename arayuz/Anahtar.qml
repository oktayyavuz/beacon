import QtQuick

/* Açık/kapalı satırı; satırın her yerine basılır. */
Item {
    id: a
    property string ad
    property string aciklama
    property bool acik: false
    signal degisti(bool v)
    width: parent ? parent.width : 300; height: Math.max(40, y.implicitHeight + 12); activeFocusOnTab: true
    Accessible.role: Accessible.CheckBox; Accessible.name: ad; Accessible.description: aciklama; Accessible.checkable: true; Accessible.checked: acik; Accessible.onToggleAction: degisti(!acik)
    Keys.onSpacePressed: degisti(!acik)
    Rectangle { anchors { fill: parent; leftMargin: -8; rightMargin: -8 } radius: 8; color: f.containsMouse ? "#0dffffff" : "transparent"; border { width: a.activeFocus ? 2 : 0; color: Tema.vurgu } }
    Column {
        id: y
        anchors { left: parent.left; right: d.left; rightMargin: 16; verticalCenter: parent.verticalCenter } spacing: 2
        Yazi { width: parent.width; text: a.ad; font.pixelSize: 15 }
        Yazi { visible: a.aciklama !== ""; width: parent.width; text: a.aciklama; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
    }
    Rectangle {
        id: d
        anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: 42; height: 24; radius: 12; color: a.acik ? Tema.vurgu : "#3b404d"
        Rectangle { width: 18; height: 18; radius: 9; y: 3; x: a.acik ? 21 : 3; color: a.acik ? Tema.koyu : "#d8dae2"; Behavior on x { enabled: !Tema.duragan; NumberAnimation { duration: 110; easing.type: Easing.OutCubic } } }
    }
    MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: a.degisti(!a.acik) }
}

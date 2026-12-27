import QtQuick

/* Yalnız açma kapama düğmesi. */
Rectangle {
    id: d
    property bool acik: false
    property string ad
    signal degisti(bool v)
    width: 46; height: 26; radius: 13; color: acik ? Tema.vurgu : "#45424c"; opacity: enabled ? 1 : .4; activeFocusOnTab: true; border { width: activeFocus ? 2 : 0; color: "#ffffff" }
    Accessible.role: Accessible.CheckBox; Accessible.name: ad; Accessible.checkable: true; Accessible.checked: acik; Accessible.onToggleAction: degisti(!acik)
    Keys.onSpacePressed: degisti(!acik)
    Rectangle { width: 20; height: 20; radius: 10; y: 3; x: d.acik ? 23 : 3; color: d.acik ? Tema.koyu : "#dcd9d4"; Behavior on x { enabled: !Tema.duragan; NumberAnimation { duration: 110; easing.type: Easing.OutCubic } } }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: d.degisti(!d.acik) }
}

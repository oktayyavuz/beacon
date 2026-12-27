import QtQuick

/* Etiketli yazı kutusu. */
Column {
    id: a
    property string ad
    property alias yazi: g.text
    property alias giris: g
    property string ornek
    property string ipucu
    property bool gizli: false
    property bool gor: false
    default property alias ek: sag.data
    signal onayla
    spacing: 7
    Yazi { visible: a.ad !== ""; text: a.ad; color: Tema.soluk; font.pixelSize: 13 }
    Rectangle {
        width: parent.width; height: 42; radius: 8; color: Tema.ust; border { width: g.activeFocus ? 2 : 0; color: Tema.vurgu }
        TextInput {
            id: g
            anchors { left: parent.left; leftMargin: 13; right: sag.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            color: "#ffffff"; font { family: "Onest"; pixelSize: 15; weight: Font.Medium } selectByMouse: true; selectionColor: Tema.vurgu; selectedTextColor: Tema.koyu; clip: true; activeFocusOnTab: true
            echoMode: a.gizli && !a.gor ? TextInput.Password : TextInput.Normal; inputMethodHints: a.gizli ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : Qt.ImhNone
            Accessible.role: Accessible.EditableText; Accessible.name: a.ad; Accessible.passwordEdit: a.gizli
            Keys.onReturnPressed: a.onayla()
            Keys.onEnterPressed: a.onayla()
            Yazi { visible: !g.text; anchors.fill: parent; text: a.ornek; color: "#6f7484"; font.pixelSize: 15 }
        }
        Row {
            id: sag
            anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
            Dugme { visible: a.gizli && g.text !== ""; width: 34; height: 34; simge: a.gor ? "password-show-off" : "password-show-on"; ad: a.gor ? "Gizle" : "Göster"; onTiklandi: a.gor = !a.gor }
        }
    }
    Yazi { visible: a.ipucu !== ""; width: parent.width; text: a.ipucu; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
}

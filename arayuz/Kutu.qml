import QtQuick

/* Kenarsız kutu; içindekiler alt alta dizilir. */
Rectangle {
    id: k
    default property alias icerik: c.data
    property real bosluk: 18
    property alias aralik: c.spacing
    width: parent ? parent.width : 300; height: c.height + 2 * bosluk; radius: 12; color: Tema.kutu
    Column { id: c; x: k.bosluk; y: k.bosluk; width: parent.width - 2 * k.bosluk; spacing: 12 }
}

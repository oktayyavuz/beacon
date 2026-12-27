import QtQuick

/* Gösterecek bir şey olmadığında ya da bir şey bozukken. */
Column {
    id: b
    property string ad
    property string metin
    property string dugme
    property string dugme2
    signal tiklandi
    signal tiklandi2
    width: Math.min(460, parent.width - 40); anchors.horizontalCenter: parent.horizontalCenter; spacing: 14; topPadding: 70
    Yazi { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: b.ad; font { pixelSize: 20; weight: Font.Bold } wrapMode: Text.Wrap; elide: Text.ElideNone }
    Yazi { visible: b.metin !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: b.metin; color: Tema.soluk; font.pixelSize: 15; lineHeight: 1.35; wrapMode: Text.Wrap; elide: Text.ElideNone }
    Row { visible: b.dugme !== ""; anchors.horizontalCenter: parent.horizontalCenter; spacing: 8; Dugme { asil: true; yazi: b.dugme; onTiklandi: b.tiklandi() } Dugme { visible: b.dugme2 !== ""; yazi: b.dugme2; onTiklandi: b.tiklandi2() } }
}

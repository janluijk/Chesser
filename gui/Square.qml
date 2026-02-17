import QtQuick

Rectangle {
    id: root

    required property bool isLight
    required property string piece

    color: isLight ? "#f0d9b5" : "#b58863"

    Text {
        anchors.centerIn: parent
        text: root.piece
        font.pixelSize: root.height * 0.75
        font.family: "Noto Sans"
        color: "#1a1a1a"
    }
}

import QtQuick

Rectangle {
    id: root

    required property bool isLight
    required property string piece
    property bool selected: false
    property bool legalTarget: false
    property bool inCheck: false

    signal clicked()

    color: selected ? "#829769"
         : legalTarget ? (isLight ? "#cdd26a" : "#aaa23a")
         : isLight ? "#f0d9b5" : "#b58863"

    Rectangle {
        anchors.fill: parent
        color: "#ccff2020"
        visible: root.inCheck
    }

    Image {
        anchors.centerIn: parent
        width: root.width * 0.85
        height: root.height * 0.85
        source: root.piece !== "" ? "pieces/" + root.piece + ".svg" : ""
        sourceSize: Qt.size(width, height)
        visible: root.piece !== ""
    }

    MouseArea {
        anchors.fill: parent
        onClicked: root.clicked()
    }
}

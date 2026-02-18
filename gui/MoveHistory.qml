import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: "#272522"

    property var moveHistory: []
    property int historyIndex: 0
    property int historyTotal: 0
    property string gameTitle: ""
    property var commentedPlies: ({})

    signal moveClicked(int index)
    signal backClicked()
    signal forwardClicked()
    signal flipClicked()
    signal saveClicked()
    signal loadClicked()

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 8
        spacing: 4

        Text {
            visible: root.gameTitle.length > 0
            text: root.gameTitle
            color: "white"
            font.pixelSize: 14
            font.bold: true
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            horizontalAlignment: Text.AlignHCenter
        }

        Rectangle {
            visible: root.gameTitle.length > 0
            Layout.fillWidth: true
            height: 1
            color: "#3a3734"
        }

        Text {
            text: "Moves"
            color: "#b0b0b0"
            font.pixelSize: 14
            font.bold: true
            Layout.alignment: Qt.AlignHCenter
        }

        ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true

            Flickable {
                contentWidth: width
                contentHeight: movesFlow.implicitHeight

                Flow {
                    id: movesFlow
                    width: parent.width
                    spacing: 2

                    // Starting position annotation indicator
                    Row {
                        visible: root.commentedPlies[0] === true
                        width: movesFlow.width
                        spacing: 2

                        Text {
                            text: ""
                            width: parent.width * 0.18
                        }

                        Rectangle {
                            width: parent.width * 0.80
                            height: 22
                            radius: 3
                            color: root.historyIndex === 0 ? "#4a7c4b" : "transparent"

                            Row {
                                anchors.centerIn: parent
                                spacing: 2

                                Text {
                                    text: "Start"
                                    color: "#b0b0b0"
                                    font.pixelSize: 12
                                    font.italic: true
                                }

                                Text {
                                    text: "*"
                                    color: "#8ab4f8"
                                    font.pixelSize: 11
                                    font.bold: true
                                }
                            }

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.moveClicked(0)
                            }
                        }
                    }

                    Repeater {
                        model: Math.ceil(root.moveHistory.length / 2)

                        Row {
                            width: movesFlow.width
                            spacing: 2

                            // Move number
                            Text {
                                text: (index + 1) + "."
                                color: "#787575"
                                font.pixelSize: 13
                                width: parent.width * 0.18
                                horizontalAlignment: Text.AlignRight
                                elide: Text.ElideRight
                                anchors.verticalCenter: parent.verticalCenter
                            }

                            // White's move
                            Rectangle {
                                width: parent.width * 0.40
                                height: 22
                                radius: 3
                                color: {
                                    let ply = index * 2 + 1;
                                    return ply === root.historyIndex ? "#4a7c4b" : "transparent";
                                }

                                Row {
                                    anchors.centerIn: parent
                                    spacing: 2

                                    Text {
                                        text: root.moveHistory[index * 2] || ""
                                        color: "white"
                                        font.pixelSize: 13
                                        elide: Text.ElideRight
                                    }

                                    Text {
                                        visible: root.commentedPlies[index * 2 + 1] === true
                                        text: "*"
                                        color: "#8ab4f8"
                                        font.pixelSize: 11
                                        font.bold: true
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.moveClicked(index * 2 + 1)
                                }
                            }

                            // Black's move (if exists)
                            Rectangle {
                                visible: index * 2 + 1 < root.moveHistory.length
                                width: parent.width * 0.40
                                height: 22
                                radius: 3
                                color: {
                                    let ply = index * 2 + 2;
                                    return ply === root.historyIndex ? "#4a7c4b" : "transparent";
                                }

                                Row {
                                    anchors.centerIn: parent
                                    spacing: 2

                                    Text {
                                        text: (index * 2 + 1 < root.moveHistory.length) ? root.moveHistory[index * 2 + 1] : ""
                                        color: "white"
                                        font.pixelSize: 13
                                        elide: Text.ElideRight
                                    }

                                    Text {
                                        visible: root.commentedPlies[index * 2 + 2] === true
                                        text: "*"
                                        color: "#8ab4f8"
                                        font.pixelSize: 11
                                        font.bold: true
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.moveClicked(index * 2 + 2)
                                }
                            }
                        }
                    }
                }
            }
        }

        Row {
            Layout.alignment: Qt.AlignHCenter
            spacing: 16

            Rectangle {
                width: 36
                height: 28
                radius: 4
                color: backMa.containsMouse ? "#4a4744" : "#3a3734"

                Text {
                    anchors.centerIn: parent
                    text: "\u25C0"
                    color: root.historyIndex > 0 ? "white" : "#666"
                    font.pixelSize: 14
                }

                MouseArea {
                    id: backMa
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.backClicked()
                }
            }

            Rectangle {
                width: 36
                height: 28
                radius: 4
                color: fwdMa.containsMouse ? "#4a4744" : "#3a3734"

                Text {
                    anchors.centerIn: parent
                    text: "\u25B6"
                    color: root.historyIndex < root.historyTotal ? "white" : "#666"
                    font.pixelSize: 14
                }

                MouseArea {
                    id: fwdMa
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.forwardClicked()
                }
            }

            Rectangle {
                width: 36
                height: 28
                radius: 4
                color: flipMa.containsMouse ? "#4a4744" : "#3a3734"

                Text {
                    anchors.centerIn: parent
                    text: "\u21C5"
                    color: "white"
                    font.pixelSize: 16
                }

                MouseArea {
                    id: flipMa
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.flipClicked()
                }
            }
        }

        Row {
            Layout.alignment: Qt.AlignHCenter
            spacing: 16

            Rectangle {
                width: 36
                height: 28
                radius: 4
                color: loadMa.containsMouse ? "#4a4744" : "#3a3734"

                Text {
                    anchors.centerIn: parent
                    text: "\uD83D\uDCC2"
                    font.pixelSize: 14
                }

                MouseArea {
                    id: loadMa
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.loadClicked()
                }
            }

            Rectangle {
                width: 36
                height: 28
                radius: 4
                color: saveMa.containsMouse ? "#4a4744" : "#3a3734"

                Text {
                    anchors.centerIn: parent
                    text: "\uD83D\uDCBE"
                    font.pixelSize: 14
                }

                MouseArea {
                    id: saveMa
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.saveClicked()
                }
            }
        }
    }
}

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    color: "#272522"

    signal gameSelected(string filepath)
    signal gameDeleted(string filepath)
    signal fenSubmitted(string fen)
    signal pgnSubmitted(string pgn)
    signal closeRequested()

    // Engine communication — set from parent
    property var sendCommand: null
    property var gameList: []
    property string activeTab: "games"

    function refreshCurrent() {
        refresh(searchField.text || "");
    }

    function refresh(query) {
        if (!sendCommand) return;
        let cmd = query && query.length > 0 ? "searchgames " + query : "listgames";
        sendCommand(cmd, function(data) {
            let raw = data.trim();
            let items = [];
            if (raw.length > 0) {
                let entries = raw.split("|");
                for (let i = 0; i < entries.length; i++) {
                    let entry = entries[i].trim();
                    if (entry.length === 0) continue;
                    let parts = entry.split("\t");
                    items.push({
                        filepath: parts[0] || "",
                        title: parts[1] || "",
                        notes: parts[2] || ""
                    });
                }
            }
            root.gameList = items;
        });
    }

    onVisibleChanged: {
        if (visible) {
            activeTab = "games";
            refresh("");
            searchField.forceActiveFocus();
        }
    }

    Keys.onEscapePressed: root.closeRequested()

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 8

        Text {
            text: "Load"
            color: "#b0b0b0"
            font.pixelSize: 16
            font.bold: true
            Layout.alignment: Qt.AlignHCenter
        }

        // Tab bar
        Row {
            Layout.fillWidth: true
            spacing: 4

            Repeater {
                model: [
                    { key: "games", label: "Saved Games" },
                    { key: "fen", label: "FEN" },
                    { key: "pgn", label: "PGN" }
                ]

                Rectangle {
                    required property var modelData
                    width: (parent.parent.width - 8) / 3
                    height: 28
                    radius: 4
                    color: root.activeTab === modelData.key ? "#4a5a7c" : (tabMa.containsMouse ? "#4a4744" : "#3a3734")

                    Text {
                        anchors.centerIn: parent
                        text: modelData.label
                        color: root.activeTab === modelData.key ? "white" : "#999"
                        font.pixelSize: 12
                        font.bold: root.activeTab === modelData.key
                    }

                    MouseArea {
                        id: tabMa
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.activeTab = modelData.key;
                            if (modelData.key === "games") {
                                searchField.forceActiveFocus();
                            } else if (modelData.key === "fen") {
                                fenInput.forceActiveFocus();
                            } else if (modelData.key === "pgn") {
                                pgnInput.forceActiveFocus();
                            }
                        }
                    }
                }
            }
        }

        // === Saved Games tab ===
        Item {
            visible: root.activeTab === "games"
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 8

                Rectangle {
                    Layout.fillWidth: true
                    height: 32
                    radius: 4
                    color: "#3a3734"

                    TextInput {
                        id: searchField
                        anchors.fill: parent
                        anchors.margins: 6
                        color: "white"
                        font.pixelSize: 14
                        clip: true

                        onTextChanged: root.refresh(text)

                        Text {
                            visible: parent.text.length === 0
                            text: "Search games..."
                            color: "#666"
                            font.pixelSize: 14
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: root.gameList.length
                    spacing: 4

                    delegate: Rectangle {
                        required property int index
                        width: ListView.view.width
                        height: Math.max(40, delegateCol.implicitHeight + 16)
                        radius: 4
                        color: delegateMa.containsMouse ? "#4a4744" : "#3a3734"

                        MouseArea {
                            id: delegateMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor

                            property bool overDelete: containsMouse &&
                                mouseX >= delBtn.x && mouseX <= delBtn.x + delBtn.width &&
                                mouseY >= delBtn.y && mouseY <= delBtn.y + delBtn.height

                            onClicked: {
                                let item = root.gameList[index];
                                if (!item) return;
                                if (overDelete) {
                                    root.gameDeleted(item.filepath);
                                } else {
                                    root.gameSelected(item.filepath);
                                }
                            }
                        }

                        Column {
                            id: delegateCol
                            anchors.left: parent.left
                            anchors.right: delBtn.left
                            anchors.top: parent.top
                            anchors.margins: 8
                            spacing: 2

                            Text {
                                id: titleText
                                text: {
                                    let item = root.gameList[index];
                                    if (item && item.title && item.title.length > 0) return item.title;
                                    let path = item ? item.filepath : "";
                                    let parts = path.split("/");
                                    return parts[parts.length - 1] || path;
                                }
                                color: "white"
                                font.pixelSize: 14
                                font.bold: true
                                elide: Text.ElideRight
                                width: parent.width
                            }

                            Text {
                                id: descText
                                visible: text.length > 0
                                text: {
                                    let item = root.gameList[index];
                                    let raw = item && item.notes ? item.notes : "";
                                    return raw.replace(/\\n/g, " ");
                                }
                                color: "#999"
                                font.pixelSize: 12
                                elide: Text.ElideRight
                                width: parent.width
                            }
                        }

                        Rectangle {
                            id: delBtn
                            anchors.right: parent.right
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.rightMargin: 6
                            width: 24
                            height: 24
                            radius: 4
                            color: delegateMa.overDelete ? "#a04040" : "transparent"
                            visible: delegateMa.containsMouse

                            Text {
                                anchors.centerIn: parent
                                text: "\u2715"
                                color: delegateMa.overDelete ? "white" : "#999"
                                font.pixelSize: 12
                            }
                        }
                    }
                }
            }
        }

        // === FEN tab ===
        Item {
            visible: root.activeTab === "fen"
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 8

                Text {
                    text: "Paste a FEN string to load a position"
                    color: "#999"
                    font.pixelSize: 12
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 60
                    radius: 4
                    color: "#3a3734"

                    TextInput {
                        id: fenInput
                        anchors.fill: parent
                        anchors.margins: 8
                        color: "white"
                        font.pixelSize: 13
                        font.family: "monospace"
                        clip: true
                        wrapMode: TextInput.Wrap

                        Keys.onEscapePressed: root.closeRequested()
                        Keys.onReturnPressed: fenLoadBtn.doLoad()

                        Text {
                            visible: parent.text.length === 0
                            text: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
                            color: "#555"
                            font.pixelSize: 13
                            font.family: "monospace"
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                }

                Text {
                    id: fenError
                    color: "#e05555"
                    font.pixelSize: 12
                    visible: text.length > 0
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }

                Rectangle {
                    id: fenLoadBtn
                    Layout.alignment: Qt.AlignHCenter
                    width: 100
                    height: 30
                    radius: 4
                    color: fenLoadMa.containsMouse ? "#5a9a5c" : "#4a7c4b"
                    opacity: fenInput.text.trim().length > 0 ? 1.0 : 0.5

                    function doLoad() {
                        let fen = fenInput.text.trim();
                        if (fen.length > 0) {
                            fenError.text = "";
                            root.fenSubmitted(fen);
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        text: "Load FEN"
                        color: "white"
                        font.pixelSize: 13
                        font.bold: true
                    }

                    MouseArea {
                        id: fenLoadMa
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: fenLoadBtn.doLoad()
                    }
                }

                Item { Layout.fillHeight: true }
            }
        }

        // === PGN tab ===
        Item {
            visible: root.activeTab === "pgn"
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 8

                Text {
                    text: "Paste PGN text to load a game"
                    color: "#999"
                    font.pixelSize: 12
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    radius: 4
                    color: "#3a3734"

                    Flickable {
                        id: pgnFlick
                        anchors.fill: parent
                        anchors.margins: 8
                        contentWidth: width
                        contentHeight: pgnInput.contentHeight
                        clip: true
                        flickableDirection: Flickable.VerticalFlick

                        TextEdit {
                            id: pgnInput
                            width: pgnFlick.width
                            color: "white"
                            font.pixelSize: 13
                            font.family: "monospace"
                            wrapMode: TextEdit.Wrap
                            selectByMouse: true

                            Keys.onEscapePressed: root.closeRequested()

                            Text {
                                visible: pgnInput.text.length === 0
                                text: "[Event \"...\"]\n[White \"...\"]\n[Black \"...\"]\n\n1. e4 e5 2. Nf3 ..."
                                color: "#555"
                                font.pixelSize: 13
                                font.family: "monospace"
                            }
                        }
                    }
                }

                Text {
                    id: pgnError
                    color: "#e05555"
                    font.pixelSize: 12
                    visible: text.length > 0
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }

                Rectangle {
                    id: pgnLoadBtn
                    Layout.alignment: Qt.AlignHCenter
                    width: 100
                    height: 30
                    radius: 4
                    color: pgnLoadMa.containsMouse ? "#5a9a5c" : "#4a7c4b"
                    opacity: pgnInput.text.trim().length > 0 ? 1.0 : 0.5

                    function doLoad() {
                        let pgn = pgnInput.text.trim();
                        if (pgn.length > 0) {
                            pgnError.text = "";
                            root.pgnSubmitted(pgn);
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        text: "Load PGN"
                        color: "white"
                        font.pixelSize: 13
                        font.bold: true
                    }

                    MouseArea {
                        id: pgnLoadMa
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: pgnLoadBtn.doLoad()
                    }
                }
            }
        }
    }
}

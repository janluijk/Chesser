import QtQuick
import QtQuick.Controls

Rectangle {
    id: root
    color: "#272522"

    property string text: ""
    property int currentPly: 0
    property int totalPlies: 0
    property var moveHistory: []
    property var allComments: ({})
    property string gameStatus: "playing"

    signal commentEdited(string text, int ply)
    signal saveRequested()

    property bool _loading: false
    property bool isGameOver: gameStatus !== "playing"

    onTextChanged: {
        if (!_loading && notesEdit.text !== root.text) {
            _loading = true;
            notesEdit.text = root.text;
            _loading = false;
        }
    }

    onIsGameOverChanged: {
        if (isGameOver) {
            buildAllCommentsView();
        }
    }

    onAllCommentsChanged: {
        if (isGameOver) {
            buildAllCommentsView();
        }
    }

    function buildAllCommentsView() {
        let lines = [];
        let comments = root.allComments || {};

        if (comments[0] && comments[0].length > 0) {
            lines.push(comments[0]);
            lines.push("");
        }

        let history = root.moveHistory || [];
        for (let i = 0; i < history.length; i++) {
            let ply = i + 1;
            if (comments[ply] && comments[ply].length > 0) {
                let moveNum;
                if (i % 2 === 0) {
                    moveNum = Math.floor(i / 2) + 1 + ". " + history[i];
                } else {
                    moveNum = Math.floor(i / 2) + 1 + "... " + history[i];
                }
                lines.push(moveNum + ": " + comments[ply]);
            }
        }

        allCommentsText.text = lines.join("\n");
    }

    // Top separator
    Rectangle {
        width: parent.width
        height: 1
        color: "#3a3734"
    }

    Row {
        anchors.fill: parent
        anchors.topMargin: 1
        anchors.margins: 8
        spacing: 8

        Text {
            text: root.isGameOver ? "All Notes" : "Notes"
            color: "#b0b0b0"
            font.pixelSize: 12
            font.bold: true
            y: 2
        }

        // Editable single-comment view
        ScrollView {
            id: editScrollView
            visible: !root.isGameOver
            width: parent.width - 60
            height: parent.height
            clip: true

            TextEdit {
                id: notesEdit
                width: editScrollView.width
                height: Math.max(implicitHeight, editScrollView.height)
                color: "white"
                font.pixelSize: 13
                wrapMode: TextEdit.Wrap
                selectByMouse: true

                Keys.onPressed: (event) => {
                    if (event.modifiers & Qt.ControlModifier && event.key === Qt.Key_S) {
                        event.accepted = true;
                        root.saveRequested();
                    }
                }

                onTextChanged: {
                    if (!root._loading) {
                        root.commentEdited(notesEdit.text, root.currentPly);
                    }
                }

                Text {
                    visible: notesEdit.text.length === 0 && !notesEdit.activeFocus
                    text: "Add note for this position..."
                    color: "#666"
                    font.pixelSize: 13
                }
            }
        }

        // Read-only all-comments view
        ScrollView {
            visible: root.isGameOver
            width: parent.width - 70
            height: parent.height
            clip: true

            Text {
                id: allCommentsText
                width: parent.width
                color: "#d0d0d0"
                font.pixelSize: 13
                wrapMode: Text.Wrap
                text: ""

                Text {
                    visible: allCommentsText.text.length === 0
                    text: "No annotations"
                    color: "#666"
                    font.pixelSize: 13
                }
            }
        }
    }
}

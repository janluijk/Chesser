import QtQuick
import Quickshell

ShellRoot {
    FloatingWindow {
        id: window
        visible: true
        title: "Chess Board"
        implicitWidth: 700
        implicitHeight: 580
        color: "#312e2b"

        // Board is square, sized so moves panel gets at least 26% of width
        // and notes panel gets at least 13% of height, with absolute minimums
        readonly property real boardSize: Math.min(
            height / 1.15,
            width / 1.35,
            height - 50,
            width - 120
        )

        Column {
            anchors.fill: parent
            spacing: 0

            Row {
                width: parent.width
                height: window.boardSize
                spacing: 0

                Board {
                    id: board
                    width: window.boardSize
                    height: window.boardSize
                }

                MoveHistory {
                    id: moveHistoryPanel
                    width: parent.width - board.width
                    height: window.boardSize
                    moveHistory: board.moveHistory
                    historyIndex: board.historyIndex
                    historyTotal: board.historyTotal
                    gameTitle: board.gameTitle
                    commentedPlies: board.commentedPlies

                    onMoveClicked: (index) => board.gotoMove(index)
                    onBackClicked: board.goBack()
                    onForwardClicked: board.goForward()
                    onFlipClicked: board.flipBoard()
                    onSaveClicked: board.openSave()
                    onLoadClicked: board.openLoad()
                }
            }

            NotesPanel {
                id: notesPanel
                width: parent.width
                height: window.height - window.boardSize
                text: board.currentComment
                currentPly: board.historyIndex
                totalPlies: board.historyTotal
                moveHistory: board.moveHistory
                gameStatus: board.gameStatus

                onCommentEdited: (text, ply) => board.setComment(ply, text)
                onSaveRequested: board.openSave()
                onIsGameOverChanged: {
                    if (isGameOver) {
                        board.getAllComments(function(comments) {
                            notesPanel.allComments = comments;
                        });
                    }
                }
            }
        }
    }
}

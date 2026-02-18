import QtQuick
import Quickshell
import Quickshell.Io

Item {
    id: root
    focus: activeDialog === ""

    property var squares: {
        let a = [];
        for (let i = 0; i < 64; i++) a.push("");
        return a;
    }

    property int selectedSquare: -1
    property var legalMoves: []
    property var legalTargets: []
    property string gameStatus: "playing"
    property int inCheckSquare: -1
    property var moveHistory: []
    property int historyIndex: 0
    property int historyTotal: 0

    property string currentFile: ""
    property string activeDialog: ""
    property var commentedPlies: ({})
    property string pendingPromoMove: ""
    property int promotionSquare: -1
    property string gameTitle: ""
    property string currentComment: ""
    property bool flipped: false
    property var arrows: []
    property int arrowDragStart: -1
    property int arrowDragCurrent: -1

    function flipBoard() { flipped = !flipped; clearArrows(); }

    function clearArrows() {
        arrows = [];
        arrowDragStart = -1;
        arrowDragCurrent = -1;
        arrowCanvas.requestPaint();
    }

    function addArrow(from, to) {
        if (from === to || from < 0 || to < 0) return;
        // Toggle: remove if already exists, otherwise add
        let existing = arrows;
        for (let i = 0; i < existing.length; i++) {
            if (existing[i].from === from && existing[i].to === to) {
                existing.splice(i, 1);
                arrows = existing.slice();
                arrowCanvas.requestPaint();
                return;
            }
        }
        existing.push({ from: from, to: to });
        arrows = existing.slice();
        arrowCanvas.requestPaint();
    }

    function boardIndexToPixel(idx) {
        let rank = Math.floor(idx / 8);
        let file = idx % 8;
        let gridCol = flipped ? 7 - file : file;
        let gridRow = flipped ? rank : 7 - rank;
        let sqSize = root.width / 8;
        return { x: gridCol * sqSize + sqSize / 2, y: gridRow * sqSize + sqSize / 2 };
    }

    function pixelToBoardIndex(px, py) {
        let sqSize = root.width / 8;
        let gridCol = Math.floor(px / sqSize);
        let gridRow = Math.floor(py / sqSize);
        if (gridCol < 0 || gridCol > 7 || gridRow < 0 || gridRow > 7) return -1;
        let file = flipped ? 7 - gridCol : gridCol;
        let rank = flipped ? gridRow : 7 - gridRow;
        return rank * 8 + file;
    }

    function setComment(ply, text) {
        root.currentComment = text;
        let encoded = text.replace(/\n/g, "\\n");
        sendCommand("setcomment " + ply + " " + encoded, function(_) {
            // Update commentedPlies locally for immediate indicator feedback
            let plies = Object.assign({}, root.commentedPlies);
            if (text.length > 0) {
                plies[ply] = true;
            } else {
                delete plies[ply];
            }
            root.commentedPlies = plies;
        });
    }

    function refreshComment() {
        sendCommand("getcomment " + historyIndex, function(data) {
            let text = data.trim().replace(/\\n/g, "\n");
            root.currentComment = text;
        });
        // Update commented plies set for move history indicators
        getAllComments(function(comments) {
            let plies = {};
            for (let p in comments) {
                if (comments[p].length > 0) {
                    plies[parseInt(p)] = true;
                }
            }
            root.commentedPlies = plies;
        });
    }

    function getAllComments(callback) {
        sendCommand("getcomments", function(data) {
            let result = {};
            let raw = data.trim();
            if (raw.length === 0) {
                callback(result);
                return;
            }
            let entries = raw.split("\x1f");
            for (let i = 0; i < entries.length; i++) {
                let parts = entries[i].split("\t");
                if (parts.length >= 2) {
                    let ply = parseInt(parts[0]);
                    let text = parts[1].replace(/\\n/g, "\n");
                    result[ply] = text;
                }
            }
            callback(result);
        });
    }

    function openSave() {
        titleInput.text = root.gameTitle;
        activeDialog = "save";
        titleInput.forceActiveFocus();
    }
    function openLoad() { activeDialog = "load"; }
    function closeDialog() {
        activeDialog = "";
        root.forceActiveFocus();
    }

    function choosePromotion(piece) {
        let moveStr = pendingPromoMove + piece;
        pendingPromoMove = "";
        promotionSquare = -1;
        sendCommand("move " + moveStr, function(data) {
            if (data.trim() === "ok") refreshAll();
        });
    }

    function cancelPromotion() {
        pendingPromoMove = "";
        promotionSquare = -1;
    }

    Keys.onPressed: (event) => {
        if (event.modifiers & Qt.ControlModifier) {
            if (event.key === Qt.Key_S) {
                event.accepted = true;
                openSave();
            } else if (event.key === Qt.Key_O) {
                event.accepted = true;
                openLoad();
            }
        } else if (event.key === Qt.Key_F) {
            event.accepted = true;
            flipBoard();
        }
    }
    Keys.onEscapePressed: {
        if (activeDialog !== "") closeDialog();
    }

    readonly property var pieceMap: ({
        'K': "wK", 'Q': "wQ", 'R': "wR", 'B': "wB", 'N': "wN", 'P': "wP",
        'k': "bK", 'q': "bQ", 'r': "bR", 'b': "bB", 'n': "bN", 'p': "bP"
    })

    // Command queue for engine communication
    property var pendingCallbacks: []
    property var commandQueue: []
    property bool waitingForResponse: false

    function sendCommand(cmd, callback) {
        commandQueue.push({ cmd: cmd, callback: callback });
        flushQueue();
    }

    function flushQueue() {
        if (waitingForResponse || commandQueue.length === 0) return;
        let item = commandQueue.shift();
        pendingCallbacks.push(item.callback);
        waitingForResponse = true;
        engine.write(item.cmd + "\n");
    }

    function handleResponse(data) {
        waitingForResponse = false;
        if (pendingCallbacks.length > 0) {
            let cb = pendingCallbacks.shift();
            if (cb) cb(data);
        }
        flushQueue();
    }

    function parseFen(fen) {
        let result = [];
        for (let i = 0; i < 64; i++) result.push("");
        let ranks = fen.split("/");
        for (let r = 0; r < 8; r++) {
            let rank = 7 - r;
            let file = 0;
            let rankStr = ranks[r];
            for (let c = 0; c < rankStr.length; c++) {
                let ch = rankStr[c];
                if (ch >= '1' && ch <= '8') {
                    file += parseInt(ch);
                } else {
                    result[rank * 8 + file] = pieceMap[ch] || "";
                    file++;
                }
            }
        }
        return result;
    }

    function refreshBoard() {
        sendCommand("fen", function(data) {
            root.squares = parseFen(data.split(" ")[0]);
        });
    }

    function refreshLegalMoves() {
        sendCommand("legalmoves", function(data) {
            root.legalMoves = data.trim().length > 0 ? data.trim().split(" ") : [];
        });
    }

    function refreshStatus() {
        sendCommand("status", function(data) {
            root.gameStatus = data.trim();
        });
    }

    function refreshCheck() {
        sendCommand("incheck", function(data) {
            root.inCheckSquare = parseInt(data.trim());
        });
    }

    function refreshHistory() {
        sendCommand("history", function(data) {
            let text = data.trim();
            if (text.length === 0) {
                root.moveHistory = [];
            } else {
                let tokens = text.split(/\s+/);
                let moves = [];
                for (let i = 0; i < tokens.length; i++) {
                    if (tokens[i].match(/^\d+\.$/)) continue;
                    moves.push(tokens[i]);
                }
                root.moveHistory = moves;
            }
        });
        sendCommand("historyindex", function(data) {
            let parts = data.trim().split(" ");
            root.historyIndex = parseInt(parts[0]);
            root.historyTotal = parseInt(parts[1]);
            // Now that historyIndex is updated, refresh the comment for the current ply
            refreshComment();
        });
    }

    function gotoMove(n) {
        sendCommand("goto " + n, function(data) {
            if (data.trim() === "ok") refreshAll();
        });
    }

    function goBack() {
        sendCommand("back", function(data) {
            if (data.trim() === "ok") refreshAll();
        });
    }

    function goForward() {
        sendCommand("forward", function(data) {
            if (data.trim() === "ok") refreshAll();
        });
    }

    function refreshMetadata() {
        sendCommand("getmeta", function(data) {
            let pairs = data.trim().split("|");
            for (let i = 0; i < pairs.length; i++) {
                let kv = pairs[i].split("\t");
                if (kv[0] === "title") root.gameTitle = kv[1] || "";
            }
        });
    }

    function refreshAll() {
        refreshBoard();
        refreshLegalMoves();
        refreshStatus();
        refreshCheck();
        refreshHistory();
        refreshMetadata();
    }

    function indexToAlgebraic(idx) {
        let file = String.fromCharCode(97 + (idx % 8));
        let rank = Math.floor(idx / 8) + 1;
        return file + rank;
    }

    function algebraicToIndex(s) {
        let file = s.charCodeAt(0) - 97;
        let rank = parseInt(s[1]) - 1;
        return rank * 8 + file;
    }

    function squareClicked(boardIndex) {
        clearArrows();
        if (gameStatus !== "playing") return;

        if (selectedSquare === -1) {
            let fromStr = indexToAlgebraic(boardIndex);
            let targets = [];
            for (let i = 0; i < legalMoves.length; i++) {
                let m = legalMoves[i];
                if (m.substring(0, 2) === fromStr) {
                    targets.push(algebraicToIndex(m.substring(2, 4)));
                }
            }
            if (targets.length > 0) {
                selectedSquare = boardIndex;
                legalTargets = targets;
            }
        } else if (boardIndex === selectedSquare) {
            selectedSquare = -1;
            legalTargets = [];
        } else {
            let fromStr = indexToAlgebraic(selectedSquare);
            let toStr = indexToAlgebraic(boardIndex);
            let moveStr = fromStr + toStr;

            let isPromotion = false;
            for (let i = 0; i < legalMoves.length; i++) {
                let m = legalMoves[i];
                if (m.substring(0, 4) === moveStr && m.length === 5) {
                    isPromotion = true;
                    break;
                }
            }

            if (isPromotion) {
                pendingPromoMove = moveStr;
                promotionSquare = boardIndex;
                selectedSquare = -1;
                legalTargets = [];
                return;
            }

            selectedSquare = -1;
            legalTargets = [];

            sendCommand("move " + moveStr, function(data) {
                if (data.trim() === "ok") refreshAll();
            });
        }
    }

    Process {
        id: engine
        command: ["/home/dlg03/programming/chess/target/debug/engine"]
        running: true
        stdinEnabled: true

        stdout: SplitParser {
            onRead: data => root.handleResponse(data)
        }

        onStarted: {
            root.sendCommand("position startpos", function(data) {
                root.refreshAll();
            });
        }
    }

    Grid {
        anchors.fill: parent
        rows: 8
        columns: 8

        Repeater {
            model: 64

            Square {
                required property int index

                width: root.width / 8
                height: root.height / 8

                property int rank: root.flipped ? Math.floor(index / 8) : 7 - Math.floor(index / 8)
                property int file: root.flipped ? 7 - (index % 8) : index % 8
                property int boardIndex: rank * 8 + file

                isLight: (rank + file) % 2 !== 0
                piece: root.squares[boardIndex] || ""
                selected: root.selectedSquare === boardIndex
                legalTarget: root.legalTargets.indexOf(boardIndex) !== -1
                inCheck: root.inCheckSquare === boardIndex

                onClicked: root.squareClicked(boardIndex)
            }
        }
    }

    // Arrow drag MouseArea overlay
    MouseArea {
        anchors.fill: parent
        z: 5
        acceptedButtons: Qt.RightButton
        hoverEnabled: false

        onPressed: (mouse) => {
            let idx = root.pixelToBoardIndex(mouse.x, mouse.y);
            root.arrowDragStart = idx;
            root.arrowDragCurrent = idx;
        }

        onPositionChanged: (mouse) => {
            if (root.arrowDragStart >= 0) {
                let idx = root.pixelToBoardIndex(mouse.x, mouse.y);
                if (idx !== root.arrowDragCurrent) {
                    root.arrowDragCurrent = idx;
                    arrowCanvas.requestPaint();
                }
            }
        }

        onReleased: (mouse) => {
            if (root.arrowDragStart >= 0) {
                let endIdx = root.pixelToBoardIndex(mouse.x, mouse.y);
                if (endIdx >= 0 && endIdx !== root.arrowDragStart) {
                    root.addArrow(root.arrowDragStart, endIdx);
                }
                root.arrowDragStart = -1;
                root.arrowDragCurrent = -1;
                arrowCanvas.requestPaint();
            }
        }
    }

    // Arrow Canvas overlay
    Canvas {
        id: arrowCanvas
        anchors.fill: parent
        z: 5

        function drawArrow(ctx, x1, y1, x2, y2, color) {
            let dx = x2 - x1;
            let dy = y2 - y1;
            let len = Math.sqrt(dx * dx + dy * dy);
            if (len < 1) return;

            let sqSize = root.width / 8;
            let lineWidth = sqSize * 0.15;
            let headLen = sqSize * 0.35;
            let headWidth = sqSize * 0.3;

            let ux = dx / len;
            let uy = dy / len;
            // Perpendicular
            let px = -uy;
            let py = ux;

            // Shorten the line so it ends at the base of the arrowhead
            let baseX = x2 - ux * headLen;
            let baseY = y2 - uy * headLen;

            ctx.strokeStyle = color;
            ctx.lineWidth = lineWidth;
            ctx.lineCap = "round";
            ctx.beginPath();
            ctx.moveTo(x1, y1);
            ctx.lineTo(baseX, baseY);
            ctx.stroke();

            // Arrowhead triangle
            ctx.fillStyle = color;
            ctx.beginPath();
            ctx.moveTo(x2, y2);
            ctx.lineTo(baseX + px * headWidth, baseY + py * headWidth);
            ctx.lineTo(baseX - px * headWidth, baseY - py * headWidth);
            ctx.closePath();
            ctx.fill();
        }

        onPaint: {
            let ctx = getContext("2d");
            ctx.clearRect(0, 0, width, height);

            let arrowColor = "rgba(0, 150, 50, 0.6)";

            // Draw persistent arrows
            for (let i = 0; i < root.arrows.length; i++) {
                let a = root.arrows[i];
                let from = root.boardIndexToPixel(a.from);
                let to = root.boardIndexToPixel(a.to);
                drawArrow(ctx, from.x, from.y, to.x, to.y, arrowColor);
            }

            // Draw drag preview
            if (root.arrowDragStart >= 0 && root.arrowDragCurrent >= 0 && root.arrowDragStart !== root.arrowDragCurrent) {
                let from = root.boardIndexToPixel(root.arrowDragStart);
                let to = root.boardIndexToPixel(root.arrowDragCurrent);
                drawArrow(ctx, from.x, from.y, to.x, to.y, "rgba(0, 150, 50, 0.3)");
            }
        }
    }

    // Save dialog overlay
    Rectangle {
        id: saveDialog
        visible: root.activeDialog === "save"
        anchors.fill: parent
        color: "#cc000000"
        z: 10

        MouseArea {
            anchors.fill: parent
            onClicked: root.closeDialog()
        }

        Rectangle {
            anchors.centerIn: parent
            width: 280
            height: saveDialogCol.implicitHeight + 32
            radius: 8
            color: "#3a3734"

            MouseArea {
                anchors.fill: parent
                onClicked: {} // absorb clicks so they don't close the dialog
            }

            Column {
                id: saveDialogCol
                anchors.fill: parent
                anchors.margins: 16
                spacing: 10

                Text {
                    text: "Save Game"
                    color: "white"
                    font.pixelSize: 16
                    font.bold: true
                    anchors.horizontalCenter: parent.horizontalCenter
                }

                Column {
                    width: parent.width
                    spacing: 4

                    Text { text: "Title"; color: "#b0b0b0"; font.pixelSize: 12 }

                    Rectangle {
                        width: parent.width
                        height: 30
                        radius: 4
                        color: "#272522"

                        TextInput {
                            id: titleInput
                            anchors.fill: parent
                            anchors.margins: 6
                            color: "white"
                            font.pixelSize: 13
                            clip: true

                            Keys.onEscapePressed: root.closeDialog()

                            Text {
                                visible: parent.text.length === 0
                                text: "e.g. Kasparov vs Deep Blue"
                                color: "#666"
                                font.pixelSize: 13
                                anchors.verticalCenter: parent.verticalCenter
                            }
                        }
                    }
                }

                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: 8

                    Rectangle {
                        width: 70
                        height: 30
                        radius: 4
                        color: cancelMa.containsMouse ? "#555" : "#4a4744"

                        Text {
                            anchors.centerIn: parent
                            text: "Cancel"
                            color: "white"
                            font.pixelSize: 13
                        }

                        MouseArea {
                            id: cancelMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.closeDialog()
                        }
                    }

                    Rectangle {
                        visible: root.currentFile.length > 0
                        width: 70
                        height: 30
                        radius: 4
                        color: saveMa.containsMouse ? "#5a9a5c" : "#4a7c4b"

                        Text {
                            anchors.centerIn: parent
                            text: "Save"
                            color: "white"
                            font.pixelSize: 13
                            font.bold: true
                        }

                        MouseArea {
                            id: saveMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.doOverwrite()
                        }
                    }

                    Rectangle {
                        width: 90
                        height: 30
                        radius: 4
                        color: saveNewMa.containsMouse ? "#5a6a9c" : "#4a5a7c"

                        Text {
                            anchors.centerIn: parent
                            text: "Save as New"
                            color: "white"
                            font.pixelSize: 13
                            font.bold: true
                        }

                        MouseArea {
                            id: saveNewMa
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.doSaveNew()
                        }
                    }
                }
            }
        }
    }

    // Load dialog overlay
    Rectangle {
        id: loadDialog
        visible: root.activeDialog === "load"
        anchors.fill: parent
        color: "#cc000000"
        z: 10

        MouseArea {
            anchors.fill: parent
            onClicked: root.closeDialog()
        }

        Rectangle {
            anchors.centerIn: parent
            width: 320
            height: 360
            radius: 8
            color: "#272522"

            MouseArea {
                anchors.fill: parent
                onClicked: {} // absorb clicks
            }

            GameLoader {
                id: gameLoader
                anchors.fill: parent
                sendCommand: root.sendCommand

                onGameDeleted: (filepath) => {
                    root.sendCommand("deletegame " + filepath, function(data) {
                        if (data.trim() === "ok") {
                            if (root.currentFile === filepath) {
                                root.currentFile = "";
                                root.refreshMetadata();
                            }
                            gameLoader.refreshCurrent();
                        }
                    });
                }
                onGameSelected: (filepath) => {
                    root.sendCommand("loadgame " + filepath, function(data) {
                        if (data.trim() === "ok") {
                            root.currentFile = filepath;
                            root.refreshAll();
                            root.closeDialog();
                        }
                    });
                }
                onFenSubmitted: (fen) => {
                    root.sendCommand("position fen " + fen, function(data) {
                        if (data.trim() === "ok") {
                            root.currentFile = "";
                            root.refreshAll();
                            root.closeDialog();
                        }
                    });
                }
                onPgnSubmitted: (pgn) => {
                    let encoded = pgn.replace(/\n/g, "|");
                    root.sendCommand("loadpgn " + encoded, function(data) {
                        if (data.trim() === "ok") {
                            root.currentFile = "";
                            root.refreshAll();
                            root.closeDialog();
                        }
                    });
                }
                onCloseRequested: root.closeDialog()
            }
        }
    }

    // Send metadata from the dialog fields, then call finish()
    function sendMetaThen(finish) {
        let title = titleInput.text.trim();
        sendCommand("setmeta title " + title, function(_) { finish(); });
    }

    function doOverwrite() {
        let parts = root.currentFile.split("/");
        let filename = parts[parts.length - 1];
        sendMetaThen(function() {
            sendCommand("savegame " + filename, function(data) {
                closeDialog();
                if (data.trim().startsWith("ok")) {
                    refreshMetadata();
                    saveConfirm.visible = true;
                    saveConfirmTimer.restart();
                }
            });
        });
    }

    function doSaveNew() {
        sendMetaThen(function() {
            sendCommand("savegame", function(data) {
                let resp = data.trim();
                closeDialog();
                if (resp.startsWith("ok")) {
                    let savedPath = resp.substring(3).trim();
                    if (savedPath.length > 0) root.currentFile = savedPath;
                    refreshMetadata();
                    saveConfirm.visible = true;
                    saveConfirmTimer.restart();
                }
            });
        });
    }

    // Save confirmation overlay
    Rectangle {
        id: saveConfirm
        visible: false
        anchors.centerIn: parent
        width: saveConfirmText.width + 30
        height: saveConfirmText.height + 16
        radius: 6
        color: "#dd2d5a27"
        z: 11

        Text {
            id: saveConfirmText
            anchors.centerIn: parent
            text: "Game saved"
            color: "white"
            font.pixelSize: 16
            font.bold: true
        }

        Timer {
            id: saveConfirmTimer
            interval: 1500
            onTriggered: saveConfirm.visible = false
        }
    }

    // Promotion picker overlay
    Rectangle {
        visible: root.promotionSquare !== -1
        anchors.fill: parent
        color: "#88000000"
        z: 10

        MouseArea {
            anchors.fill: parent
            onClicked: root.cancelPromotion()
        }

        Column {
            id: promoColumn
            property int promoRank: root.promotionSquare >= 0 ? Math.floor(root.promotionSquare / 8) : 0
            property int promoFile: root.promotionSquare >= 0 ? root.promotionSquare % 8 : 0
            property bool isWhite: promoRank === 7
            // Convert board coords to grid coords for positioning
            property int gridCol: root.flipped ? 7 - promoFile : promoFile
            property int gridRow: root.flipped ? promoRank : 7 - promoRank
            property bool pickerGoesDown: root.flipped ? !isWhite : isWhite
            property real sqSize: root.width / 8
            x: gridCol * sqSize
            y: pickerGoesDown ? gridRow * sqSize : (gridRow - 3) * sqSize

            Repeater {
                model: {
                    let color = promoColumn.isWhite ? "w" : "b";
                    return [
                        { piece: "q", img: color + "Q" },
                        { piece: "r", img: color + "R" },
                        { piece: "b", img: color + "B" },
                        { piece: "n", img: color + "N" }
                    ];
                }

                Rectangle {
                    required property var modelData
                    required property int index
                    width: promoColumn.sqSize
                    height: promoColumn.sqSize
                    color: promoItemMa.containsMouse ? "#6a9a6c" : "#f0d9b5"
                    border.color: "#333"
                    border.width: 1

                    Image {
                        anchors.centerIn: parent
                        width: parent.width * 0.85
                        height: parent.height * 0.85
                        source: "pieces/" + modelData.img + ".svg"
                        sourceSize: Qt.size(width, height)
                    }

                    MouseArea {
                        id: promoItemMa
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.choosePromotion(modelData.piece)
                    }
                }
            }
        }
    }

    // Status overlay
    Rectangle {
        visible: root.gameStatus !== "playing"
        anchors.centerIn: parent
        width: statusText.width + 40
        height: statusText.height + 20
        radius: 8
        color: "#dd000000"

        Text {
            id: statusText
            anchors.centerIn: parent
            text: {
                if (root.gameStatus.startsWith("checkmate")) {
                    let winner = root.gameStatus.split(" ")[1];
                    return "Checkmate! " + (winner === "white" ? "White" : "Black") + " wins!";
                } else if (root.gameStatus === "stalemate") {
                    return "Stalemate! Draw.";
                }
                return "";
            }
            color: "white"
            font.pixelSize: 24
            font.bold: true
        }
    }
}

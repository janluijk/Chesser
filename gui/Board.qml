import QtQuick

Item {
    id: root

    property var squares: startingPosition()

    function startingPosition() {
        return parseFen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
    }

    function parseFen(fen) {
        let pieceMap = {
            'K': '\u2654', 'Q': '\u2655', 'R': '\u2656', 'B': '\u2657', 'N': '\u2658', 'P': '\u2659',
            'k': '\u265A', 'q': '\u265B', 'r': '\u265C', 'b': '\u265D', 'n': '\u265E', 'p': '\u265F'
        };

        let result = [];
        for (let i = 0; i < 64; i++) result.push("");

        let ranks = fen.split("/");
        for (let r = 0; r < 8; r++) {
            let rank = 7 - r; // FEN starts from rank 8 (index 7)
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

                property int rank: 7 - Math.floor(index / 8)
                property int file: index % 8
                property int boardIndex: rank * 8 + file

                isLight: (rank + file) % 2 !== 0
                piece: root.squares[boardIndex] || ""
            }
        }
    }
}

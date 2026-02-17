import QtQuick
import Quickshell

ShellRoot {
    FloatingWindow {
        visible: true
        implicitWidth: 520
        implicitHeight: 520
        color: "#312e2b"

        Board {
            id: board
            anchors.centerIn: parent
            width: 480
            height: 480
        }
    }
}

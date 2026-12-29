import QtQuick
import design
import "../tokens"

Rectangle {
    id: root

    property string message: ""
    property bool undoable: false
    property bool open: false
    signal undone

    function show(text: string): void {
        say(text, false);
    }

    function offerUndo(text: string): void {
        say(text, true);
    }

    function say(text: string, canUndo: bool): void {
        message = text;
        undoable = canUndo;
        open = true;
        timer.restart();
    }

    function hide(): void {
        open = false;
    }

    implicitWidth: line.implicitWidth + 36
    height: 34
    radius: 17
    color: Colors.mix(Colors.background, Colors.accent, 0.16)
    opacity: ease.value
    visible: opacity > 0.01
    enabled: open
    transform: Translate {
        y: 14 * (1 - ease.value)
    }

    Ease {
        id: ease
        to: root.open ? 1 : 0
        speed: 12
    }

    Timer {
        id: timer
        interval: 5000
        onTriggered: root.open = false
    }

    Row {
        id: line
        anchors.centerIn: parent
        spacing: 28

        Label {
            text: root.message
            textFormat: Text.PlainText
            color: Colors.foreground
            font.pixelSize: Sizes.note
        }
        Press {
            visible: root.undoable
            width: undo.implicitWidth
            height: undo.implicitHeight
            onClicked: root.undone()

            Label {
                id: undo
                text: "Undo"
                color: Colors.accent
                font.pixelSize: Sizes.note
                font.weight: Font.DemiBold
            }
        }
    }
}

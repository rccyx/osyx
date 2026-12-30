import QtQuick
import QtQuick.Window
import design
import "components"
import "edit"
import "list"
import "play"
import "record"
import "tokens"

Window {
    id: root

    required property var look
    required property var library
    required property var recorder
    required property var player
    required property var editor

    property string screen: "list"
    readonly property real unit: Math.max(Spacing.smallest, Math.min(Spacing.biggest, width / Spacing.width, height / Spacing.height))
    readonly property real pixel: 1 / (unit * Screen.devicePixelRatio)

    title: "Voice Recorder"
    width: Spacing.width
    height: Spacing.height
    visible: true
    color: Colors.alpha(Colors.background, Spacing.windowOpacity)

    Binding {
        target: Colors
        property: "palette"
        value: root.look.colors
    }

    function back(): void {
        player.pause();
        screen = "list";
    }

    function listen(row: int): void {
        toast.hide();
        list.select(row);
        library.choose(row);
        play.begin();
        screen = "play";
    }

    function edit(row: int): void {
        toast.hide();
        player.pause();
        library.choose(row);
        cut.begin();
        screen = "edit";
    }

    function undo(): void {
        if (toast.open && toast.undoable) {
            toast.hide();
            library.undo();
        }
    }

    Connections {
        target: root.recorder
        function onChanged() {
            if (root.recorder.active)
                root.screen = "record";
            else if (root.screen === "record")
                root.screen = "list";
        }
        function onSaid(message) {
            toast.show(message);
        }
    }
    Connections {
        target: root.library.recordings
        function onAdded(row) {
            list.select(row);
        }
    }
    Connections {
        target: root.library
        function onTrashed(message) {
            toast.offerUndo(message);
        }
        function onSaid(message) {
            toast.show(message);
        }
    }
    Connections {
        target: root.editor
        function onLeft() {
            root.back();
        }
    }
    Connections {
        target: root.player
        function onSaid(message) {
            toast.show(message);
        }
    }

    Item {
        id: stage
        width: root.width / root.unit
        height: root.height / root.unit
        scale: root.unit
        transformOrigin: Item.TopLeft
        focus: true

        readonly property var screens: ({
                "list": list,
                "record": record,
                "play": play,
                "edit": cut
            })

        Keys.onPressed: event => {
            if (event.modifiers & Qt.ControlModifier) {
                if (event.key === Qt.Key_Z)
                    root.undo();
                return;
            }
            const arrow = [Qt.Key_Left, Qt.Key_Right, Qt.Key_Up, Qt.Key_Down].includes(event.key);
            event.accepted = event.isAutoRepeat && !arrow || screens[root.screen].press(event);
        }

        TapHandler {
            onPressedChanged: if (pressed)
                stage.forceActiveFocus()
        }

        ListScreen {
            id: list
            anchors.fill: parent
            shown: root.screen === "list"
            library: root.library
            recorder: root.recorder
            pixel: root.pixel
            onRecorded: root.recorder.start()
            onListened: row => root.listen(row)
            onEdited: row => root.edit(row)
            onClosed: stage.forceActiveFocus()
        }

        RecordScreen {
            id: record
            anchors.fill: parent
            shown: root.screen === "record"
            recorder: root.recorder
            pixel: root.pixel
        }

        PlayScreen {
            id: play
            anchors.fill: parent
            shown: root.screen === "play"
            library: root.library
            player: root.player
            pixel: root.pixel
            onBack: root.back()
            onEdited: root.edit(root.library.open_row())
            onRemoved: {
                const row = root.library.open_row();
                root.back();
                root.library.remove(row);
            }
            onClosed: stage.forceActiveFocus()
        }

        EditScreen {
            id: cut
            anchors.fill: parent
            shown: root.screen === "edit"
            library: root.library
            player: root.player
            editor: root.editor
            pixel: root.pixel
            onBack: root.back()
            onClosed: stage.forceActiveFocus()
        }

        Toast {
            id: toast
            anchors.right: parent.right
            anchors.rightMargin: Math.max(24, (stage.width - Spacing.listWidth) / 2)
            y: root.screen === "list" ? stage.height - Spacing.listButton - height / 2 : stage.height - height - 6
            onUndone: root.undo()
        }
    }
}

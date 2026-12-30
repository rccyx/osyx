import QtQuick
import design
import voice
import "../components"

Item {
    id: root

    required property var recording
    required property var player
    required property var editor
    required property real pixel
    required property bool shown
    property bool flipped: false

    readonly property real startX: place(editor.selection.start)
    readonly property real endX: place(editor.selection.end)
    readonly property real labelShift: Math.max(0, 64 - endX + startX) / 2

    function place(seconds: real): real {
        return (seconds - from.value) / Math.max(0.01, to.value - from.value) * width;
    }

    function reset(): void {
        from.jump(editor.view.from);
        to.jump(editor.view.to);
        clock.sync();
    }

    function onHandle(x: real): bool {
        return Math.min(Math.abs(x - startX), Math.abs(x - endX)) < start.width / 2;
    }

    function drag(x: real): void {
        edge.x = x;
        editor.drag_handle(x / width);
    }

    Ease {
        id: from
        to: root.editor.view.from
        speed: 20
    }
    Ease {
        id: to
        to: root.editor.view.to
        speed: 20
    }
    Ease {
        id: flip
        to: root.flipped ? 1 : 0
        speed: 14
    }

    Ticker {
        id: clock
        moving: root.shown && root.player.playing
        rate: root.player.speed
        onValueChanged: if (moving)
            root.editor.follow(value)

        function read(): real {
            return root.editor.position();
        }
    }
    Connections {
        target: root.editor
        function onCursor_moved() {
            clock.sync();
        }
    }

    FrameAnimation {
        id: edge
        property real x: 0
        readonly property int way: x < 0 ? -1 : x > root.width ? 1 : 0
        running: (start.dragging || end.dragging) && way !== 0
        onTriggered: root.editor.drag_handle_past(way, Math.min(0.05, frameTime))
    }

    Item {
        anchors.fill: parent
        clip: true

        Rectangle {
            x: root.startX
            width: root.endX - root.startX
            height: parent.height
            radius: 6
            color: Colors.accent
            opacity: 0.075 * (1 - flip.value)
        }

        Strip {
            anchors.fill: parent
            levels: root.recording.wave
            from: from.value
            to: to.value
            start: root.editor.selection.start
            end: root.editor.selection.end
            flip: flip.value
            accent: Colors.accent
            muted: Colors.muted
            pixel: root.pixel
        }
    }

    CursorGrip {
        anchors.fill: parent
        editor: root.editor

        function taken(x: real): bool {
            return root.onHandle(x);
        }
    }

    CutHandle {
        id: start
        x: root.startX - width / 2
        height: parent.height
        seconds: root.editor.selection.start
        shift: -root.labelShift
        picked: root.editor.start_picked
        onGrabbed: root.editor.pick_start()
        onDragged: x => root.drag(x)
    }
    CutHandle {
        id: end
        x: root.endX - width / 2
        height: parent.height
        seconds: root.editor.selection.end
        shift: root.labelShift
        picked: root.editor.end_picked
        onGrabbed: root.editor.pick_end()
        onDragged: x => root.drag(x)
    }

    Cursor {
        x: root.place(clock.value)
        height: parent.height
        visible: x > -2 && x < root.width + 2
        headOnly: root.editor.cursor_over_the_cut
    }

    CursorGrip {
        y: -height
        width: parent.width
        height: 30
        editor: root.editor
    }

    Overview {
        y: parent.height + 38
        width: parent.width
        editor: root.editor
        from: from.value
        to: to.value
    }
}

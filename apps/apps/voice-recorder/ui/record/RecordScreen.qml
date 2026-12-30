import QtQuick
import design
import voice
import "../components"
import "../tokens"

Page {
    id: root

    required property var recorder
    required property real pixel

    property int focused: -1

    onShownChanged: focused = -1

    function step(by: int): void {
        focused = focused < 0 ? 1 + by : (focused + by + 3) % 3;
    }

    function enter(): void {
        if (focused === 0)
            recorder.discard();
        else if (focused === 1)
            recorder.toggle();
        else
            recorder.finish();
    }

    function press(event: var): bool {
        switch (event.key) {
        case Qt.Key_Space:
            root.recorder.toggle();
            return true;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            enter();
            return true;
        case Qt.Key_Left:
        case Qt.Key_Backtab:
            step(-1);
            return true;
        case Qt.Key_Right:
        case Qt.Key_Tab:
            step(1);
            return true;
        case Qt.Key_D:
        case Qt.Key_Delete:
        case Qt.Key_Escape:
            root.recorder.discard();
            return true;
        }
        return false;
    }

    Ticker {
        id: clock
        moving: root.recorder.active && !root.recorder.paused

        function read(): real {
            return root.recorder.seconds();
        }
    }

    Connections {
        target: root.recorder
        function onChanged() {
            if (root.recorder.active)
                clock.sync();
        }
    }

    Item {
        y: (root.height - height) / 2
        width: root.width
        height: Spacing.height

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.titleTop
            text: root.recorder.name
            color: Colors.foreground
            font.pixelSize: Typography.title
            font.weight: Font.Medium
        }

        MicLine {
            y: Spacing.subtitleTop
            size: Typography.note
            recorder: root.recorder
        }

        Tape {
            x: Spacing.tapeInset
            y: Spacing.waveTop
            width: parent.width - 2 * Spacing.tapeInset
            height: Spacing.waveHeight
            levels: root.recorder.wave
            skipped: root.recorder.skipped
            seconds: clock.value
            strength: 1 - 0.5 * resting.value
            live: true
            accent: Colors.accent
            muted: Colors.muted
            pixel: root.pixel

            Ease {
                id: resting
                to: root.recorder.paused ? 1 : 0
                speed: 10
            }
        }

        Playhead {}

        Digits {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.digitsTop
            seconds: clock.value
        }

        IconButton {
            x: parent.width / 2 - Spacing.besideButton - width / 2
            y: Spacing.buttonLine - height / 2
            icon: "trash"
            size: 19
            ringed: true
            hot: Red.color
            focused: root.focused === 0
            onClicked: root.recorder.discard()
        }

        RoundButton {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.buttonLine - height / 2
            face: root.recorder.paused ? "record" : "pause"
            color: Red.color
            focused: root.focused === 1
            onClicked: root.recorder.toggle()
        }

        IconButton {
            x: parent.width / 2 + Spacing.besideButton - width / 2
            y: Spacing.buttonLine - height / 2
            icon: "check"
            size: 21
            ringed: true
            focused: root.focused === 2
            onClicked: root.recorder.finish()
        }
    }
}

import QtQuick
import "../components"
import "../tokens"

Page {
    id: root

    required property var library
    required property var player
    required property var editor
    required property real pixel
    signal back
    signal closed

    readonly property real zoomStep: 0.7

    function begin(): void {
        editor.begin();
        cutter.reset();
    }

    function press(event: var): bool {
        const far = (event.modifiers & Qt.ShiftModifier) !== 0;
        switch (event.key) {
        case Qt.Key_Space:
            editor.toggle();
            return true;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            editor.enter();
            return true;
        case Qt.Key_Escape:
            editor.leave();
            return true;
        case Qt.Key_Left:
            editor.nudge(-1, far);
            return true;
        case Qt.Key_Right:
            editor.nudge(1, far);
            return true;
        case Qt.Key_Tab:
            editor.pick_next(1);
            return true;
        case Qt.Key_Backtab:
            editor.pick_next(-1);
            return true;
        case Qt.Key_Plus:
        case Qt.Key_Equal:
            editor.zoom_selection(zoomStep);
            return true;
        case Qt.Key_Minus:
            editor.zoom_selection(1 / zoomStep);
            return true;
        case Qt.Key_K:
            editor.keep();
            return true;
        case Qt.Key_X:
            editor.cut();
            return true;
        case Qt.Key_R:
            heading.begin();
            return true;
        }
        return false;
    }

    WaveGestures {
        anchors.fill: parent
        onZoomed: (factor, x) => root.editor.zoom(factor, (x - cutter.x) / cutter.width)
        onMoved: pixels => root.editor.pan(pixels / cutter.width * (root.editor.view.to - root.editor.view.from))
    }

    Item {
        y: (root.height - height) / 2
        width: root.width
        height: Spacing.height

        Heading {
            id: heading
            width: parent.width
            name: root.library.open.name
            date: root.library.open.date
            onBack: root.back()
            onRenamed: name => root.library.rename(root.library.open_row(), name)
            onClosed: root.closed()
        }

        Cutter {
            id: cutter
            x: Spacing.cutterInset
            y: Spacing.waveTop
            width: parent.width - 2 * Spacing.cutterInset
            height: Spacing.waveHeight
            shown: root.shown
            recording: root.library.open
            player: root.player
            editor: root.editor
            pixel: root.pixel
            flipped: cut.hovered || root.editor.cutting
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.choiceLine - height / 2
            spacing: 26

            Choice {
                anchors.verticalCenter: parent.verticalCenter
                text: "Keep only this"
                confirming: root.editor.keeping
                onClicked: root.editor.keep()
            }
            RoundButton {
                face: root.player.playing ? "pause" : "play"
                onClicked: root.editor.toggle()
            }
            Choice {
                id: cut
                anchors.verticalCenter: parent.verticalCenter
                text: "Cut this out"
                confirming: root.editor.cutting
                onClicked: root.editor.cut()
            }
        }
    }
}

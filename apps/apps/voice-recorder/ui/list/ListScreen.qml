pragma ComponentBehavior: Bound

import QtQuick
import design
import "../components"
import "../tokens"

Page {
    id: root

    required property var library
    required property var recorder
    required property real pixel
    signal recorded
    signal listened(int row)
    signal edited(int row)
    signal closed

    readonly property real span: Math.min(width - 2 * Spacing.listInset, Spacing.listWidth)

    function select(row: int): void {
        list.currentIndex = row;
        list.positionViewAtIndex(row, ListView.Contain);
    }

    function press(event: var): bool {
        const row = list.currentIndex;
        const some = row >= 0;
        switch (event.key) {
        case Qt.Key_Space:
            root.recorded();
            return true;
        case Qt.Key_Down:
            list.incrementCurrentIndex();
            return true;
        case Qt.Key_Up:
            list.decrementCurrentIndex();
            return true;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            if (some)
                root.listened(row);
            return true;
        case Qt.Key_R:
            if (some)
                list.currentItem.begin();
            return true;
        case Qt.Key_E:
            if (some)
                root.edited(row);
            return true;
        case Qt.Key_D:
            if (some)
                root.library.remove(row);
            return true;
        }
        return false;
    }

    MicLine {
        y: Spacing.titleTop
        recorder: root.recorder
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        y: Spacing.listTop + list.height / 2 - height / 2
        text: "Nothing here yet"
        color: Colors.muted
        opacity: 0.6 * empty.value
        font.pixelSize: Typography.button

        Ease {
            id: empty
            to: root.library.recordings.count === 0 ? 1 : 0
            speed: 8
        }
    }

    ListView {
        id: list
        anchors.horizontalCenter: parent.horizontalCenter
        y: Spacing.listTop
        width: root.span
        height: Math.max(Spacing.row, root.height - Spacing.listTop - Spacing.listFooter)
        clip: true
        model: root.library.recordings
        currentIndex: 0
        boundsBehavior: Flickable.StopAtBounds
        highlightMoveDuration: Motion.entrance
        highlightMoveVelocity: -1
        highlightResizeDuration: 0
        highlight: Item {
            visible: root.library.recordings.count > 0
            Rectangle {
                y: (Spacing.row - Spacing.card) / 2
                width: parent.width
                height: Spacing.card
                radius: Spacing.cardRadius
                color: Colors.accent
                opacity: 0.085
            }
        }

        delegate: RecordingRow {
            width: list.width
            pixel: root.pixel
            selected: ListView.isCurrentItem
            readonly property real middle: y - list.contentY + height / 2
            opacity: Math.max(0, Math.min(1, Math.min(middle, list.height - middle) / 36))
            onPicked: selected ? root.listened(index) : root.select(index)
            onEdited: root.edited(index)
            onRemoved: root.library.remove(index)
            onRenamed: name => root.library.rename(index, name)
            onClosed: root.closed()
        }

        add: Transition {
            NumberAnimation {
                property: "scale"
                from: 0.94
                to: 1
                duration: Motion.transition
                easing.type: Easing.OutCubic
            }
        }
        displaced: Transition {
            NumberAnimation {
                properties: "y"
                duration: Motion.transition
                easing.type: Easing.OutCubic
            }
        }
    }

    ScrollRail {
        x: list.x + list.width + 23 - width / 2 - 1.5
        y: list.y
        list: list
    }

    RoundButton {
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.height - Spacing.listButton - height / 2
        face: "record"
        color: Red.color
        onClicked: root.recorded()
    }

    Label {
        x: list.x
        y: root.height - Spacing.listButton - height / 2
        text: root.library.recordings.summary
        color: Colors.muted
        opacity: 0.75
        font.pixelSize: Typography.small
        font.weight: Font.Medium
    }
}

import QtQuick
import QtQuick.Controls
import design
import "../tokens"

Item {
    id: root

    property alias list: view
    property alias model: view.model
    property alias delegate: view.delegate
    property string label
    property bool typing: false
    property bool matching: false
    signal typed(string text)
    signal erased
    signal cleared

    implicitHeight: 360

    Glass {
        anchors.fill: parent
    }

    HoverHandler {
        enabled: root.typing
        onHoveredChanged: {
            if (hovered)
                view.forceActiveFocus();
        }
    }

    Text {
        id: caption
        visible: root.label.length > 0
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.margins: Spacing.inset
        text: root.label.toUpperCase()
        color: Colors.alpha(Colors.muted, 0.7)
        font.family: Typography.display
        font.pixelSize: Typography.eyebrow
        font.letterSpacing: Typography.eyebrowTracking
    }

    ListView {
        id: view
        anchors.fill: parent
        anchors.margins: Spacing.gap / 2
        anchors.rightMargin: Spacing.gap
        anchors.topMargin: caption.visible ? Spacing.inset + caption.height + Spacing.gap / 2 : Spacing.gap / 2
        clip: true
        currentIndex: -1
        onModelChanged: currentIndex = root.matching ? 0 : -1
        boundsBehavior: Flickable.StopAtBounds
        highlightMoveDuration: Motion.transition
        keyNavigationEnabled: true
        activeFocusOnTab: true

        Keys.onPressed: event => {
            if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                const choice = view.currentItem as Choice;
                if (choice)
                    choice.clicked();
                event.accepted = true;
            } else if (!root.typing) {
                return;
            } else if (event.key === Qt.Key_Backspace) {
                root.erased();
                event.accepted = true;
            } else if (event.key === Qt.Key_Escape) {
                root.cleared();
                event.accepted = true;
            } else if (event.text.length === 1 && event.text.trim().length === 1) {
                root.typed(event.text);
                event.accepted = true;
            }
        }

        WheelHandler {
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            onWheel: event => {
                const step = event.pixelDelta.y !== 0 ? event.pixelDelta.y : event.angleDelta.y / 120 * Spacing.rowHeight * 3;
                const bottom = view.originY + Math.max(0, view.contentHeight - view.height);
                view.contentY = Math.max(view.originY, Math.min(bottom, view.contentY - step));
            }
        }

        ScrollBar.vertical: ScrollBar {
            id: bar
            policy: view.contentHeight > view.height ? ScrollBar.AlwaysOn : ScrollBar.AlwaysOff
            parent: root
            x: root.width - width - Spacing.gap / 3
            y: view.y
            height: view.height
            padding: 0
            minimumSize: 0.08

            background: Item {}
            contentItem: Rectangle {
                implicitWidth: Spacing.scrollbar
                radius: width / 2
                color: Colors.alpha(Colors.foreground, bar.pressed || bar.hovered ? Effects.scrollActive : Effects.scrollIdle)

                Behavior on color {
                    ColorAnimation {
                        duration: Motion.transition
                    }
                }
            }
        }
    }
}

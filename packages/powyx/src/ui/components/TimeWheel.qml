pragma ComponentBehavior: Bound
import QtQuick
import ".."
import "../primitives"

Item {
    id: root

    required property string label
    required property int count
    required property int value

    signal valueSelected(int value)

    objectName: label.toLowerCase() + "Column"
    implicitWidth: 88
    implicitHeight: Style.spacing.wheelHeight + Style.spacing.wheelLabelHeight
    activeFocusOnTab: enabled

    readonly property bool emphasized: activeFocus || pointer.containsMouse
    property string digitBuffer: ""

    Accessible.role: Accessible.SpinBox
    Accessible.name: label
    Accessible.description: String(value)

    function select(next) {
        const bounded = Math.max(0, Math.min(count - 1, next));
        if (enabled && bounded !== value)
            valueSelected(bounded);
    }

    function step(amount) {
        digitBuffer = "";
        digitTimeout.stop();
        select(value + amount);
    }

    onActiveFocusChanged: if (!activeFocus) {
        digitBuffer = "";
        digitTimeout.stop();
    }

    Timer {
        id: digitTimeout
        interval: 750
        onTriggered: root.digitBuffer = ""
    }

    TextLabel {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        text: root.label.toUpperCase()
        font.pixelSize: 9
        font.letterSpacing: Style.typography.uppercaseSpacing
        color: root.emphasized ? Style.colors.accent : Style.colors.textFaint
        Behavior on color {
            ColorAnimation {
                duration: Style.animations.fast
            }
        }
    }

    ListView {
        id: wheel

        objectName: root.label.toLowerCase() + "Wheel"
        anchors.bottom: parent.bottom
        width: parent.width
        height: Style.spacing.wheelHeight
        clip: true
        model: root.count
        currentIndex: root.value
        highlightRangeMode: ListView.StrictlyEnforceRange
        preferredHighlightBegin: (height - Style.spacing.wheelRow) / 2
        preferredHighlightEnd: preferredHighlightBegin + Style.spacing.wheelRow
        highlightMoveDuration: Style.animations.wheel
        highlightMoveVelocity: -1
        snapMode: ListView.SnapToItem
        boundsBehavior: Flickable.StopAtBounds
        interactive: false
        keyNavigationEnabled: false

        delegate: Item {
            id: digit
            required property int index
            width: wheel.width
            height: Style.spacing.wheelRow

            readonly property real distance: Math.abs(y + height / 2 - wheel.contentY - wheel.height / 2) / height
            readonly property bool selected: index === wheel.currentIndex

            TextLabel {
                anchors.centerIn: parent
                text: String(digit.index).padStart(2, "0")
                font.pixelSize: digit.selected ? Style.typography.wheel : Style.typography.wheelMuted
                font.weight: Style.typography.weightMedium
                color: Style.colors.accent
                opacity: digit.selected ? (root.emphasized ? 1 : 0.68) : Math.max(0, 0.44 - digit.distance * 0.17)

                Behavior on font.pixelSize {
                    NumberAnimation {
                        duration: Style.animations.fast
                    }
                }
                Behavior on opacity {
                    NumberAnimation {
                        duration: Style.animations.fast
                    }
                }
            }
        }
    }

    MouseArea {
        id: pointer
        anchors.fill: parent
        hoverEnabled: true
        scrollGestureEnabled: true
        cursorShape: Qt.SizeVerCursor
        property real remainder: 0
        property real dragY: 0
        property bool dragged: false

        onWheel: event => {
            const pixels = event.pixelDelta.y;
            const angle = event.angleDelta.y;
            if (pixels === 0 && angle === 0) {
                event.accepted = false;
                return;
            }

            root.forceActiveFocus();
            remainder += pixels !== 0 ? pixels / 20 : angle / 120;
            const steps = Math.trunc(remainder);
            if (steps !== 0) {
                remainder -= steps;
                root.step(-steps);
            }
            event.accepted = true;
        }

        onPressed: mouse => {
            root.forceActiveFocus();
            dragY = mouse.y;
            dragged = false;
        }

        onPositionChanged: mouse => {
            if (pressed) {
                const steps = Math.trunc((dragY - mouse.y) / 15);
                if (steps !== 0) {
                    dragged = true;
                    dragY -= steps * 15;
                    root.step(steps);
                }
            }
        }

        onReleased: mouse => {
            if (!dragged && containsMouse && mouse.y >= wheel.y) {
                const relative = mouse.y - wheel.y - wheel.height / 2;
                root.step(Math.round(relative / Style.spacing.wheelRow));
            }
        }
    }

    Keys.onPressed: event => {
        if (event.key >= Qt.Key_0 && event.key <= Qt.Key_9 && !event.isAutoRepeat) {
            const digit = String(event.key - Qt.Key_0);
            const candidate = digitBuffer + digit;
            if (Number(candidate) < root.count)
                root.select(Number(candidate));

            digitBuffer = candidate.length < 2 ? candidate : "";
            digitTimeout.restart();
            event.accepted = true;
        }
    }

    Keys.onUpPressed: root.step(-1)
    Keys.onDownPressed: root.step(1)
}

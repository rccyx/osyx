import QtQuick
import "../tokens"

Item {
    id: root

    required property string text
    property bool primary: false
    property bool danger: false
    property bool active: true
    signal clicked

    implicitWidth: Math.max(Spacing.buttonWidth, label.implicitWidth + 2 * Spacing.inset)
    implicitHeight: Spacing.buttonHeight
    opacity: active ? 1 : 0.4
    enabled: active
    activeFocusOnTab: primary

    Keys.onReturnPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }
    Keys.onEnterPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }

    Behavior on opacity {
        NumberAnimation {
            duration: Motion.transition
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: root.primary
        radius: Spacing.control
        color: root.danger ? Colors.danger : Colors.accent
        scale: tap.pressed ? 0.98 : 1
        border.width: root.activeFocus ? 2 : 0
        border.color: Colors.foreground

        Behavior on scale {
            NumberAnimation {
                duration: Motion.pointer
            }
        }
    }

    Tile {
        anchors.fill: parent
        visible: !root.primary
        cornerRadius: Spacing.control
        enabledTile: root.active
        onClicked: root.clicked()
    }

    Text {
        id: label
        anchors.centerIn: parent
        text: root.text
        color: root.primary ? Colors.ink : Colors.foreground
        font.family: Typography.display
        font.pixelSize: Typography.button
        font.weight: Font.DemiBold
    }

    HoverHandler {
        enabled: root.primary
        cursorShape: root.active ? Qt.PointingHandCursor : Qt.ArrowCursor
    }

    TapHandler {
        id: tap
        enabled: root.primary
        gesturePolicy: TapHandler.DragThreshold
        onTapped: {
            if (root.active)
                root.clicked();
        }
    }
}

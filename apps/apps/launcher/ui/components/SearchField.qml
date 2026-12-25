import QtQuick
import "../tokens"

Item {
    id: root
    required property var backend
    required property real scaleFactor
    property alias input: field
    Rectangle {
        objectName: "searchUnderline"
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: Math.max(1, root.scaleFactor)
        color: Style.alpha(root.backend.theme.foreground, field.activeFocus ? Effects.searchFocusedOpacity : Effects.searchIdleOpacity)
        Behavior on color {
            ColorAnimation {
                duration: Motion.transition
            }
        }
    }

    Item {
        id: lens
        height: Spacing.lensSize * root.scaleFactor
        width: height
        anchors.verticalCenter: parent.verticalCenter
        x: Spacing.lensInset * root.scaleFactor

        Rectangle {
            width: parent.width * 0.71
            height: width
            radius: width / 2
            color: "transparent"
            border.color: root.backend.theme.muted
            border.width: Math.max(1, Spacing.lensStroke * root.scaleFactor)
        }
        Rectangle {
            width: parent.width * 0.38
            height: Math.max(1, Spacing.lensStroke * root.scaleFactor)
            x: parent.width * 0.55
            y: parent.height * 0.66
            transformOrigin: Item.Left
            rotation: 45
            color: root.backend.theme.muted
            radius: height
        }
    }

    TextInput {
        id: field
        objectName: "searchInput"
        anchors.left: lens.right
        anchors.leftMargin: Spacing.searchInset * root.scaleFactor
        anchors.right: parent.right
        anchors.rightMargin: Spacing.searchInset * root.scaleFactor
        anchors.verticalCenter: parent.verticalCenter
        clip: true
        color: root.backend.theme.foreground
        selectionColor: root.backend.theme.accent
        selectedTextColor: root.backend.theme.background
        font.family: Typography.family
        font.pixelSize: Typography.search * root.scaleFactor
        maximumLength: 512
        selectByMouse: true
        onTextChanged: root.backend.search(text)

        Keys.priority: Keys.BeforeItem
        Keys.onPressed: event => {
            switch (event.key) {
            case Qt.Key_Tab:
                root.backend.cycle(event.modifiers & Qt.ShiftModifier ? -1 : 1);
                break;
            case Qt.Key_Backtab:
                root.backend.cycle(-1);
                break;
            case Qt.Key_Up:
                root.backend.move(0, -1);
                break;
            case Qt.Key_Down:
                root.backend.move(0, 1);
                break;
            case Qt.Key_Left:
                if (event.modifiers & Qt.ControlModifier) {
                    event.accepted = false;
                    return;
                }
                root.backend.move(-1, 0);
                break;
            case Qt.Key_Right:
                if (event.modifiers & Qt.ControlModifier) {
                    event.accepted = false;
                    return;
                }
                root.backend.move(1, 0);
                break;
            case Qt.Key_Escape:
                root.backend.cancel();
                break;
            default:
                event.accepted = false;
                return;
            }
            event.accepted = true;
        }

        Text {
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            visible: field.text.length === 0
            text: "Find an app..."
            color: root.backend.theme.muted
            font: field.font
        }
    }

    TapHandler {
        onTapped: field.forceActiveFocus()
    }
}

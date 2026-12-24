import QtQuick
import QtQuick.Controls
import "../tokens"

TextField {
    id: root

    property bool secret: false
    property bool wrong: false
    property bool revealed: false

    implicitHeight: Spacing.fieldHeight
    leftPadding: 0
    rightPadding: secret ? Spacing.fieldHeight : 0
    echoMode: secret && !revealed ? TextInput.Password : TextInput.Normal
    passwordCharacter: "•"
    color: Colors.foreground
    placeholderTextColor: Colors.alpha(Colors.muted, 0.6)
    selectionColor: Colors.alpha(Colors.accent, 0.35)
    selectedTextColor: Colors.foreground
    font.family: Typography.text
    font.pixelSize: Typography.body
    inputMethodHints: secret ? Qt.ImhSensitiveData | Qt.ImhNoPredictiveText : Qt.ImhNone

    Text {
        visible: root.secret
        anchors.right: parent.right
        width: Spacing.fieldHeight
        height: parent.height
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        text: root.revealed ? "\uf070" : "\uf06e"
        color: Colors.alpha(Colors.foreground, eye.containsMouse ? 1 : 0.6)
        font.family: Typography.mono
        font.pixelSize: Typography.icon

        MouseArea {
            id: eye
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.revealed = !root.revealed
        }
    }

    background: Item {
        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: 1
            color: root.wrong ? Colors.alpha(Colors.danger, 0.8) : Colors.alpha(Colors.foreground, root.activeFocus ? Effects.fieldFocused : Effects.fieldIdle)

            Behavior on color {
                ColorAnimation {
                    duration: Motion.transition
                }
            }
        }
    }
}

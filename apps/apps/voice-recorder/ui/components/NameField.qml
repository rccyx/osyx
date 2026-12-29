pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

FocusScope {
    id: root

    required property string name
    property bool centered: false
    property bool editing: false
    property real most: 300
    property color color: Colors.foreground
    signal renamed(string name)
    signal closed

    implicitWidth: Math.min(most, editing ? field.implicitWidth + 4 : label.implicitWidth)
    implicitHeight: label.implicitHeight

    Keys.onPressed: event => event.accepted = true

    function begin(): void {
        editing = true;
        field.text = name;
        field.forceActiveFocus();
        field.selectAll();
    }

    function finish(keep: bool): void {
        if (!editing)
            return;
        editing = false;
        if (keep && field.text.trim() !== "")
            renamed(field.text);
        closed();
    }

    Label {
        id: label
        anchors.fill: parent
        visible: !root.editing
        text: root.name
        textFormat: Text.PlainText
        elide: Text.ElideRight
        horizontalAlignment: root.centered ? Text.AlignHCenter : Text.AlignLeft
        color: root.color
        font.pixelSize: Sizes.title
        font.weight: Font.Medium
    }

    TextInput {
        id: field
        anchors.fill: parent
        visible: root.editing
        clip: true
        maximumLength: 80
        color: Colors.foreground
        selectionColor: Colors.alpha(Colors.accent, 0.35)
        selectedTextColor: Colors.foreground
        horizontalAlignment: root.centered ? Text.AlignHCenter : Text.AlignLeft
        font.family: Typography.text
        font.pixelSize: Sizes.title
        font.weight: Font.Medium
        onAccepted: root.finish(true)
        onActiveFocusChanged: if (!activeFocus)
            root.finish(true)
        Keys.onEscapePressed: root.finish(false)
        cursorDelegate: Rectangle {
            width: 1.6
            radius: 0.8
            color: Colors.accent
            visible: field.cursorVisible
        }
    }
}

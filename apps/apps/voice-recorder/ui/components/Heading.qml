import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property string name
    required property string date
    signal back
    signal renamed(string name)
    signal closed

    function begin(): void {
        title.begin();
    }

    height: 90

    IconButton {
        x: Spacing.edge
        y: Spacing.iconTop
        icon: "back"
        size: 18
        onClicked: root.back()
    }

    Press {
        id: tap
        anchors.centerIn: title
        width: title.width + 20
        height: 28
        onClicked: title.begin()

        Rectangle {
            anchors.fill: parent
            radius: 8
            visible: !title.editing
            color: Colors.accent
            opacity: 0.09 * tap.warmth
        }
    }

    NameField {
        id: title
        anchors.horizontalCenter: parent.horizontalCenter
        y: Spacing.titleTop
        width: Math.max(editing ? 120 : 0, implicitWidth)
        most: Math.max(80, root.width - 260)
        centered: true
        name: root.name
        onRenamed: name => root.renamed(name)
        onClosed: root.closed()
    }

    Label {
        anchors.horizontalCenter: parent.horizontalCenter
        y: Spacing.subtitleTop
        text: root.date
        color: Colors.muted
        opacity: 0.65
        font.pixelSize: Typography.note
    }
}

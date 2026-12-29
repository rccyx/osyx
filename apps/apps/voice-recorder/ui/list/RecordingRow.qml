import QtQuick
import design
import voice
import "../components"
import "../tokens"

Item {
    id: root

    required property int index
    required property string name
    required property string date
    required property real seconds
    required property var wave
    required property real pixel
    property bool selected: false
    signal picked
    signal edited
    signal removed
    signal renamed(string name)
    signal closed

    height: Spacing.row

    function begin(): void {
        title.begin();
    }

    Ease {
        id: chosen
        to: root.selected ? 1 : 0
    }
    Ease {
        id: tools
        to: root.selected || card.hovered ? 1 : 0
    }

    Press {
        id: card
        y: (Spacing.row - Spacing.card) / 2
        width: parent.width
        height: Spacing.card
        onClicked: root.picked()

        Rectangle {
            anchors.fill: parent
            radius: Spacing.cardRadius
            color: Colors.muted
            opacity: 0.05 * card.warmth * (1 - chosen.value)
        }

        NameField {
            id: title
            x: Spacing.cardInset
            y: 13
            width: editing ? Math.max(120, implicitWidth) : most
            most: Math.max(60, picture.x - 48)
            name: root.name
            opacity: 0.85 + 0.15 * chosen.value
            onRenamed: name => root.renamed(name)
            onClosed: root.closed()
        }

        Label {
            x: Spacing.cardInset
            y: 35
            text: root.date
            color: Colors.muted
            opacity: 0.6
            font.pixelSize: Sizes.small
        }

        Thumb {
            id: picture
            x: time.x - width - 14
            anchors.verticalCenter: parent.verticalCenter
            width: 191
            height: 33
            levels: root.wave
            lit: chosen.value
            accent: Colors.accent
            muted: Colors.muted
            pixel: root.pixel
        }

        Label {
            id: time
            x: parent.width - Spacing.cardInset - width - 104 * tools.value
            width: Math.max(38, implicitWidth)
            anchors.verticalCenter: parent.verticalCenter
            horizontalAlignment: Text.AlignRight
            text: Time.length(root.seconds)
            color: Colors.muted
            opacity: root.seconds > 0 ? 0.8 : 0
            font.pixelSize: Sizes.body
        }

        Row {
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: Spacing.iconGap
            opacity: tools.value
            visible: opacity > 0.4

            IconButton {
                icon: "pencil"
                onClicked: root.begin()
            }
            IconButton {
                icon: "scissors"
                onClicked: root.edited()
            }
            IconButton {
                icon: "trash"
                hot: Red.color
                onClicked: root.removed()
            }
        }
    }
}

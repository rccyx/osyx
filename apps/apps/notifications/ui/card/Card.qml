import QtQuick
import design
import "../tokens"

Slab {
    id: root

    required property string title
    required property string body
    required property string icon
    required property url picture
    required property string letter
    required property string age
    required property bool measured
    required property int progress

    implicitHeight: Math.max(Sizes.cardHeight * unit, 2 * Sizes.cardTop * unit + Math.max(face.implicitHeight, words.implicitHeight))

    Item {
        anchors.fill: parent
        anchors.leftMargin: Sizes.cardSide * root.unit
        anchors.rightMargin: Sizes.cardSide * root.unit

        Face {
            id: face
            anchors.verticalCenter: parent.verticalCenter
            icon: root.icon
            picture: root.picture
            letter: root.letter
            unit: root.unit
            accent: root.urgent ? Colors.danger : Colors.accent
        }

        Words {
            id: words
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: face.right
            anchors.leftMargin: face.blank ? 0 : Sizes.cardGap * root.unit
            anchors.right: time.left
            anchors.rightMargin: Sizes.cardGap * root.unit
            title: root.title
            body: root.body
            urgent: root.urgent
            measured: root.measured
            progress: root.progress
            unit: root.unit
        }

        Label {
            id: time
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            text: root.age
            color: Colors.muted
            font.pixelSize: Sizes.age * root.unit
            font.features: {
                "tnum": 1
            }
        }
    }
}

import QtQuick
import Qt5Compat.GraphicalEffects
import design
import "../tokens"

Item {
    id: root

    required property string icon
    required property url picture
    required property string letter
    required property real unit
    required property color accent

    readonly property bool pictured: String(picture) !== "" && photo.status !== Image.Error
    readonly property bool wide: photo.implicitWidth > 1.3 * photo.implicitHeight
    readonly property bool lettered: icon === "" && !pictured && letter !== ""
    readonly property bool blank: icon === "" && !pictured && letter === ""
    readonly property real corner: (wide ? Sizes.shotRadius : Sizes.iconRadius) * unit

    implicitWidth: blank ? 0 : (pictured && wide ? Sizes.shotWidth : Sizes.icon) * unit
    implicitHeight: (pictured && wide ? Sizes.shotHeight : Sizes.icon) * unit

    Icon {
        anchors.fill: parent
        visible: root.icon !== ""
        name: root.icon
        color: root.accent
    }

    Image {
        id: photo
        anchors.fill: parent
        visible: false
        source: root.picture
        sourceSize: Qt.size(Math.ceil(2 * Sizes.shotWidth * root.unit), Math.ceil(2 * Sizes.shotWidth * root.unit))
        fillMode: Image.PreserveAspectCrop
    }

    Loader {
        anchors.fill: parent
        active: root.pictured

        sourceComponent: OpacityMask {
            source: photo
            maskSource: Rectangle {
                width: root.width
                height: root.height
                radius: root.corner
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: root.pictured
        radius: root.corner
        color: "transparent"
        border.color: Colors.alpha(Colors.foreground, 0.25)
    }

    Rectangle {
        anchors.fill: parent
        visible: root.lettered
        radius: Sizes.iconRadius * root.unit
        color: Colors.alpha(root.accent, Opacity.tint)
        border.color: Colors.alpha(root.accent, 0.45)

        Label {
            anchors.centerIn: parent
            text: root.letter
            color: root.accent
            font.pixelSize: Sizes.letter * root.unit
            font.weight: Font.Bold
        }
    }
}

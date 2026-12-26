import QtQuick
import design
import "../tokens"

Tile {
    id: root
    objectName: "tilePlane"

    required property var app
    required property var colors
    required property real scaleFactor
    activeFocusOnTab: false
    bright: true
    hoverStrength: 0.78
    followDuration: Motion.pointer
    cornerRadius: Metrics.radius * scaleFactor

    readonly property real inset: Math.min(width * Spacing.tileInsetWidth, height * Spacing.tileInsetHeight, Spacing.tileInset * scaleFactor)
    readonly property real iconSize: Math.min(width * Spacing.iconWidthFraction, height * Spacing.iconHeightFraction, (app.prominent ? Spacing.iconProminent : app.compact ? Spacing.iconCompact : Spacing.iconRegular) * scaleFactor)
    readonly property real labelSize: Math.min(width * Sizes.tileWidthFraction, height * Sizes.tileHeightFraction, (app.prominent ? Sizes.tileProminent : app.compact ? Sizes.tileCompact : Sizes.tileRegular) * scaleFactor)

    Image {
        id: icon
        objectName: "appIcon"
        x: root.inset
        y: root.inset
        width: root.iconSize
        height: width
        source: root.app.icon.length ? "image://launcher-icons/" + root.colors.foreground.toString().slice(1) + "/" + root.app.icon : ""
        sourceSize: Qt.size(Math.ceil(root.iconSize * Screen.devicePixelRatio), Math.ceil(root.iconSize * Screen.devicePixelRatio))
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        visible: status === Image.Ready
    }

    Rectangle {
        anchors.fill: icon
        visible: !icon.visible
        radius: width * Spacing.initialRadiusFraction
        color: Colors.alpha(root.colors.accent, Effects.initialOpacity)
        Label {
            anchors.centerIn: parent
            text: root.app.name.slice(0, 1).toUpperCase()
            font.pixelSize: Math.max(1, parent.width * Sizes.initialFraction)
            color: root.colors.foreground
        }
    }

    Label {
        objectName: "appLabel"
        anchors.left: parent.left
        anchors.leftMargin: root.inset
        anchors.right: parent.right
        anchors.rightMargin: root.inset
        anchors.bottom: parent.bottom
        anchors.bottomMargin: root.inset
        text: root.app.name
        elide: Text.ElideRight
        color: root.colors.foreground
        font.weight: Sizes.tileWeight
        font.pixelSize: Math.max(1, root.labelSize)
    }
}

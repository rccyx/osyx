import QtQuick
import design

ShaderEffect {
    id: root

    property real cornerRadius: Metrics.radius
    property real lightX: Effects.pointerX
    property real lightY: Effects.pointerY
    property real interaction: 0
    property bool selected: false
    property color rim: Colors.foreground

    readonly property size plane: Qt.size(width, height)
    readonly property point light: Qt.point(lightX, lightY)
    readonly property vector3d edge: selected ? Qt.vector3d(Effects.rimTopSelected, Effects.rimMiddleSelected, Effects.rimBottomSelected) : Qt.vector3d(Effects.rimTop, Effects.rimMiddle, Effects.rimBottom)
    readonly property color background: Colors.background
    readonly property color surface: Colors.surface
    readonly property color foreground: Colors.foreground
    readonly property color accent: Colors.accent
    readonly property color border: Colors.border

    fragmentShader: Qt.resolvedUrl("../generated/glass.frag.qsb")

    PlainGlass {
        anchors.fill: parent
        visible: GraphicsInfo.api === GraphicsInfo.Software
        cornerRadius: root.cornerRadius
        interaction: root.interaction
        rim: Colors.alpha(root.rim, root.edge.x)
    }
}

import QtQuick
import design

Item {
    id: root

    required property Image stone
    property real unit: 10
    property real cornerRadius: 1.6 * unit
    property bool lifted: false
    property bool running: false
    property bool alarming: false
    property real interaction: 0
    property point light: Qt.point(width * Effects.pointerX, height * Effects.pointerY)
    property color rim: Colors.foreground
    property color border: Colors.border
    property color accent: Colors.accent

    readonly property real spread: lifted ? 5 * unit : 0
    readonly property bool drawn: GraphicsInfo.api !== GraphicsInfo.Software
    property real glow: running ? 1 : 0
    property real heat: alarming ? 1 : 0
    property real turn: 0
    property real pulse: 0

    Behavior on glow {
        NumberAnimation {
            duration: Motion.long
        }
    }

    Behavior on heat {
        NumberAnimation {
            duration: Motion.long
        }
    }

    NumberAnimation on turn {
        running: root.glow > 0 && root.visible && root.drawn
        from: 0
        to: 1
        duration: Motion.orbit
        loops: Animation.Infinite
    }

    SequentialAnimation on pulse {
        running: root.heat > 0 && root.visible && root.drawn
        loops: Animation.Infinite

        NumberAnimation {
            to: 1
            duration: Motion.alarm / 2
            easing.type: Curve.sine
        }
        NumberAnimation {
            to: 0
            duration: Motion.alarm / 2
            easing.type: Curve.sine
        }
    }

    Loader {
        anchors.fill: parent
        anchors.margins: -root.spread
        active: root.drawn

        sourceComponent: ShaderEffect {
            readonly property var picture: root.stone
            readonly property real cornerRadius: root.cornerRadius
            readonly property real spread: root.spread
            readonly property real unit: root.unit
            readonly property real pictured: root.stone.status === Image.Ready ? 1 : 0
            readonly property real pictureShape: root.stone.implicitWidth > 0 ? root.stone.implicitHeight / root.stone.implicitWidth : 1
            readonly property real interaction: root.interaction
            readonly property real lift: root.lifted ? 1 : 0
            readonly property real running: root.glow
            readonly property real turn: Math.round(root.turn * Motion.orbitSteps) / Motion.orbitSteps
            readonly property real alarm: Math.round(root.pulse * root.heat * Motion.glowSteps) / Motion.glowSteps
            readonly property size plane: Qt.size(root.width, root.height)
            readonly property point light: root.light
            readonly property color background: Colors.background
            readonly property color foreground: Colors.foreground
            readonly property color accent: root.accent
            readonly property color border: root.border
            readonly property color rim: root.rim

            fragmentShader: Qt.resolvedUrl("../generated/marble.frag.qsb")
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: !root.drawn
        radius: root.cornerRadius
        color: Colors.background
        border.color: Colors.alpha(root.rim, 0.46)
    }
}

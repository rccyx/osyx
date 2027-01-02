import QtQuick
import Qt5Compat.GraphicalEffects
import design
import "../tokens"

Item {
    id: root

    required property var backend
    readonly property bool aside: backend.typing && backend.icon === "fingerprint"
    readonly property bool unlocking: backend.checking && backend.icon === "key"
    readonly property bool glowing: backend.waiting || backend.checking && !unlocking
    property real pulse
    readonly property real breath: Math.round(pulse * Motion.glowSteps) / Motion.glowSteps

    width: Sizes.markSize
    height: Sizes.markSize

    SequentialAnimation on pulse {
        running: root.glowing
        loops: Animation.Infinite

        NumberAnimation {
            from: 0
            to: 1
            duration: Motion.breathe / 2
            easing.type: Easing.InOutSine
        }
        NumberAnimation {
            from: 1
            to: 0
            duration: Motion.breathe / 2
            easing.type: Easing.InOutSine
        }
    }

    SequentialAnimation {
        running: root.unlocking
        loops: Animation.Infinite
        onStarted: settle.stop()
        onStopped: settle.start()

        NumberAnimation {
            target: root
            property: "rotation"
            to: 90
            duration: Timing.turn
            easing.type: Easing.InOutCubic
        }
        PauseAnimation {
            duration: Timing.turnRest
        }
        NumberAnimation {
            target: root
            property: "rotation"
            to: 0
            duration: Timing.turn
            easing.type: Easing.InOutCubic
        }
        PauseAnimation {
            duration: Timing.turnRest
        }
    }

    NumberAnimation {
        id: settle
        target: root
        property: "rotation"
        to: 0
        duration: Motion.transition
        easing.type: Easing.OutCubic
    }

    Glow {
        anchors.fill: face
        source: icon
        radius: Sizes.glow
        samples: 2 * Sizes.glow + 1
        color: Colors.accent
        opacity: root.glowing ? root.breath * face.opacity : root.backend.accepted ? 1 : 0
        visible: opacity > 0
    }

    Item {
        id: face
        anchors.centerIn: parent
        width: Sizes.icon
        height: Sizes.icon
        opacity: root.backend.waiting ? 0.4 + 0.6 * root.breath : root.aside ? 0.55 : 1

        Icon {
            id: icon
            objectName: "mark"
            anchors.fill: parent
            name: root.backend.icon
            color: root.backend.missed ? Colors.danger : root.aside ? Colors.muted : Colors.accent

            Behavior on color {
                ColorAnimation {
                    duration: Motion.transition
                }
            }
        }
    }
}

import QtQuick
import design
import "../tokens"

Transition {
    id: root

    SequentialAnimation {
        PauseAnimation {
            duration: Math.min(root.ViewTransition.index - Math.min(...root.ViewTransition.targetIndexes), Timing.staggered) * Motion.stagger
        }
        ParallelAnimation {
            NumberAnimation {
                property: "x"
                to: root.ViewTransition.item ? root.ViewTransition.item.width / 3 : 0
                duration: Motion.close
                easing.type: Curve.leave
            }
            NumberAnimation {
                property: "opacity"
                to: 0
                duration: Motion.close
                easing.type: Curve.leave
            }
        }
    }
}

import QtQuick
import design

Transition {
    id: root

    readonly property Saved card: ViewTransition.item as Saved

    SequentialAnimation {
        ScriptAction {
            script: root.card.gather()
        }
        ParallelAnimation {
            NumberAnimation {
                property: "tuck"
                to: root.card ? root.card.place : 0
                duration: Motion.pop
                easing.type: Curve.out
            }
            NumberAnimation {
                property: "opacity"
                to: 0
                duration: Motion.pop
                easing.type: Curve.leave
            }
        }
    }
}

import QtQuick
import design

Item {
    id: root

    required property bool opened
    required property int order

    property bool waiting: false

    opacity: 0
    scale: 0.92

    onOpenedChanged: if (opened && waiting)
        rise.start()

    Component.onCompleted: {
        waiting = !opened;
        if (opened) {
            opacity = 1;
            scale = 1;
        }
    }

    SequentialAnimation {
        id: rise
        objectName: "rise"

        PauseAnimation {
            duration: root.order * Motion.stagger
        }
        ParallelAnimation {
            NumberAnimation {
                target: root
                property: "opacity"
                to: 1
                duration: Motion.transition
                easing.type: Easing.OutQuart
            }
            NumberAnimation {
                target: root
                property: "scale"
                to: 1
                duration: Motion.transition * 1.3
                easing.type: Easing.OutBack
            }
        }
    }
}

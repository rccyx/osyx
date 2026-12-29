import QtQuick
import design
import ".."

Item {
    id: root

    required property bool expanded
    required property int contentHeight
    default property alias contents: body.data

    implicitHeight: expanded ? contentHeight + Style.spacing.panelGap : 0
    height: implicitHeight
    visible: expanded || height > 0
    enabled: expanded
    clip: true

    Behavior on implicitHeight {
        NumberAnimation {
            duration: Motion.transition
            easing.type: Easing.BezierSpline
            easing.bezierCurve: [0.16, 1, 0.3, 1, 1, 1]
        }
    }

    Item {
        id: body

        width: root.width
        height: root.contentHeight
        y: Style.spacing.panelGap + (root.expanded ? 0 : -9)
        opacity: root.expanded ? 1 : 0
        scale: root.expanded ? 1 : 0.985

        Behavior on y {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Easing.OutQuart
            }
        }

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.entrance
            }
        }

        Behavior on scale {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Easing.OutQuart
            }
        }
    }
}

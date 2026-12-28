import QtQuick
import Qt5Compat.GraphicalEffects
import ".."

Item {
    Rectangle {
        anchors.fill: parent
        color: Style.colors.bgDeep
        opacity: 0.76
    }

    RadialGradient {
        anchors.fill: parent
        opacity: 0.6
        gradient: Gradient {
            GradientStop {
                position: 0
                color: Style.colors.transparent
            }
            GradientStop {
                position: 0.6
                color: Style.colors.vignetteMid
            }
            GradientStop {
                position: 1
                color: Style.colors.vignetteEdge
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        opacity: 0.03
        color: Style.colors.black
    }
}

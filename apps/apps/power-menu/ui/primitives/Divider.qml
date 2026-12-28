import QtQuick
import ".."

Rectangle {
    implicitHeight: 1
    height: implicitHeight
    gradient: Gradient {
        orientation: Gradient.Horizontal
        GradientStop {
            position: 0
            color: Style.colors.transparent
        }
        GradientStop {
            position: 0.5
            color: Style.colors.panelBorder
        }
        GradientStop {
            position: 1
            color: Style.colors.transparent
        }
    }
}

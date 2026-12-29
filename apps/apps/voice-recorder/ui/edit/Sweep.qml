import QtQuick
import QtQuick.Shapes

Shape {
    id: root

    required property color color
    required property real radius
    property real line: 1.6

    preferredRendererType: Shape.CurveRenderer

    ShapePath {
        strokeWidth: -1
        fillRule: ShapePath.OddEvenFill
        fillGradient: ConicalGradient {
            centerX: root.width / 2
            centerY: root.height / 2

            NumberAnimation on angle {
                from: 360
                to: 0
                duration: 2000
                loops: Animation.Infinite
                running: root.visible
            }

            GradientStop {
                position: 0
                color: root.color
            }
            GradientStop {
                position: 0.55
                color: Qt.rgba(root.color.r, root.color.g, root.color.b, 0.12)
            }
            GradientStop {
                position: 0.97
                color: Qt.rgba(root.color.r, root.color.g, root.color.b, 0.12)
            }
            GradientStop {
                position: 1
                color: root.color
            }
        }

        PathRectangle {
            width: root.width
            height: root.height
            radius: root.radius
        }
        PathRectangle {
            x: root.line
            y: root.line
            width: root.width - 2 * root.line
            height: root.height - 2 * root.line
            radius: root.radius - root.line
        }
    }
}

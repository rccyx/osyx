import QtQuick
import design

Rectangle {
    id: root

    required property real cornerRadius
    required property real interaction
    required property color rim

    radius: cornerRadius
    border.color: rim
    gradient: Gradient {
        GradientStop {
            position: 0
            color: Colors.alpha(Colors.mix(Colors.surface, Colors.foreground, Effects.glassTopMix), Effects.glassTopOpacity)
        }
        GradientStop {
            position: Effects.glassMidpoint
            color: Colors.alpha(Colors.mix(Colors.surface, Colors.foreground, Effects.glassMiddleMix), Effects.glassMiddleOpacity)
        }
        GradientStop {
            position: 1
            color: Colors.alpha(Colors.mix(Colors.surface, Colors.background, Effects.glassBottomMix), Effects.glassBottomOpacity)
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: Colors.alpha(Colors.accent, Effects.glowMiddleOpacity * root.interaction)
    }
}

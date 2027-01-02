import QtQuick
import design

Gradient {
    GradientStop {
        position: 0
        color: Colors.alpha(Colors.background, Effects.veilEdge)
    }
    GradientStop {
        position: Effects.veilNear
        color: Colors.alpha(Colors.background, Effects.veilNearOpacity)
    }
    GradientStop {
        position: Effects.veilFar
        color: Colors.alpha(Colors.background, Effects.veilFarOpacity)
    }
    GradientStop {
        position: 1
        color: Colors.alpha(Colors.background, 0)
    }
}

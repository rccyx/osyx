import QtQuick
import Qt5Compat.GraphicalEffects
import design
import "../tokens"

RadialGradient {
    height: Sizes.shade
    verticalOffset: -height / 2
    horizontalRadius: width * Sizes.shadeSpread
    verticalRadius: height
    gradient: Gradient {
        GradientStop {
            position: 0.3
            color: Colors.alpha(Colors.background, 0.96)
        }
        GradientStop {
            position: 0.58
            color: Colors.alpha(Colors.background, 0.62)
        }
        GradientStop {
            position: 1
            color: Colors.alpha(Colors.background, 0)
        }
    }
}

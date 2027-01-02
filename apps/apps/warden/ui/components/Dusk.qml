import QtQuick
import Qt5Compat.GraphicalEffects
import design
import "../tokens"

RadialGradient {
    height: Sizes.dusk
    verticalOffset: -height / 2
    horizontalRadius: width * Sizes.duskSpread
    verticalRadius: height
    gradient: Veil {}
}

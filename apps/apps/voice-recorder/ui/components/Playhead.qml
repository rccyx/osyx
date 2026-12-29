import QtQuick
import design
import "../tokens"

Rectangle {
    x: (parent.width - width) / 2
    y: Spacing.waveTop
    width: 2
    height: Spacing.waveHeight
    radius: 1
    color: Colors.accent
}

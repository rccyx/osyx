import QtQuick
import design
import "../tokens"

Label {
    id: root

    required property bool chosen

    signal pressed

    topPadding: Sizes.tabTop
    bottomPadding: Sizes.tabBottom
    color: chosen ? Colors.accent : hover.hovered ? Colors.foreground : Colors.alpha(Colors.foreground, Opacity.faint)
    font.pixelSize: Sizes.tab
    font.weight: Weight.row

    Accessible.role: Accessible.PageTab
    Accessible.name: text
    Accessible.onPressAction: pressed()

    Behavior on color {
        ColorAnimation {
            duration: Motion.color
        }
    }

    HoverHandler {
        id: hover
        margin: Metrics.section
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        margin: Metrics.section
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.pressed()
    }
}

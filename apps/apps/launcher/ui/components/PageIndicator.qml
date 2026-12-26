pragma ComponentBehavior: Bound
import QtQuick
import design
import "../tokens"

Flickable {
    id: root
    required property var backend
    required property real scaleFactor
    contentWidth: indicators.width
    contentHeight: height
    width: Math.min(indicators.width, parent.width * Spacing.indicatorWidthFraction)
    height: Spacing.footerHeight * scaleFactor
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    interactive: contentWidth > width

    function centerActive(): void {
        const item = buttons.itemAt(backend.page);
        if (item)
            contentX = Math.max(0, Math.min(contentWidth - width, item.x + item.width / 2 - width / 2));
    }

    Row {
        id: indicators
        height: root.height
        spacing: Spacing.indicatorGap * root.scaleFactor
        Repeater {
            id: buttons
            model: root.backend.pageCount
            delegate: Item {
                id: marker
                objectName: "pageMarker" + index
                required property int index
                readonly property bool active: root.backend.page === index
                width: (active ? Spacing.activeMarkerWidth : Spacing.inactiveMarkerWidth) * root.scaleFactor
                height: root.height
                Behavior on width {
                    NumberAnimation {
                        duration: Motion.transition
                        easing.type: Easing.OutCubic
                        onFinished: root.centerActive()
                    }
                }
                Rectangle {
                    anchors.centerIn: parent
                    width: (marker.active ? Metrics.activeDot : Metrics.dotSize) * root.scaleFactor
                    height: Metrics.dotSize * root.scaleFactor
                    radius: height / 2
                    color: marker.active ? root.backend.theme.accent : Colors.alpha(root.backend.theme.muted, Effects.indicatorOpacity)
                    Behavior on width {
                        NumberAnimation {
                            duration: Motion.transition
                        }
                    }
                    Behavior on color {
                        ColorAnimation {
                            duration: Motion.transition
                        }
                    }
                }
                TapHandler {
                    onTapped: root.backend.goTo(marker.index)
                }
            }
        }
    }

    Connections {
        target: root.backend
        function onViewChanged() {
            Qt.callLater(root.centerActive);
        }
    }
}

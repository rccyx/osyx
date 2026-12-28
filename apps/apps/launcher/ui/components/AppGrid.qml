pragma ComponentBehavior: Bound
import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var backend
    required property real scaleFactor
    required property bool opened
    readonly property int columnCount: backend.featured ? 12 : 3
    readonly property int rowCount: backend.featured ? 4 : 3
    readonly property real gap: Metrics.gap * scaleFactor
    readonly property real cellWidth: (width - gap * (columnCount - 1)) / columnCount
    readonly property real cellHeight: (height - gap * (rowCount - 1)) / rowCount
    property int previousPage: 0

    clip: true

    Item {
        id: pageContent
        objectName: "pageContent"
        width: root.width
        height: root.height

        Repeater {
            model: root.backend.tiles
            delegate: Entrance {
                id: entry
                required property var modelData
                required property int index
                opened: root.opened
                order: index
                x: modelData.column * (root.cellWidth + root.gap)
                y: modelData.row * (root.cellHeight + root.gap)
                width: modelData.columns * (root.cellWidth + root.gap) - root.gap
                height: modelData.rows * (root.cellHeight + root.gap) - root.gap

                AppTile {
                    anchors.fill: parent
                    app: entry.modelData
                    colors: root.backend.theme
                    scaleFactor: root.scaleFactor
                    selected: root.backend.selected === entry.index
                    onClicked: root.backend.activate(entry.index)
                }
            }
        }

        Label {
            anchors.centerIn: parent
            visible: root.backend.count === 0
            text: root.backend.total === 0 ? "No applications configured." : "No applications found."
            font.pixelSize: Sizes.empty * root.scaleFactor
            color: root.backend.theme.muted
        }
    }

    NumberAnimation {
        id: transition
        objectName: "pageTransition"
        target: pageContent
        property: "opacity"
        to: 1
        duration: Paging.duration
        easing.type: Easing.OutCubic
    }

    Connections {
        target: root.backend
        function onViewChanged() {
            if (root.previousPage !== root.backend.page) {
                transition.stop();
                pageContent.opacity = Paging.startOpacity;
                transition.start();
                root.previousPage = root.backend.page;
            }
        }
    }

    DragHandler {
        id: swipe
        target: null
        yAxis.enabled: false
        property real distance: 0
        onActiveTranslationChanged: {
            if (active)
                distance = activeTranslation.x;
        }
        onActiveChanged: {
            if (active) {
                distance = activeTranslation.x;
            } else if (Math.abs(distance) >= Paging.swipeThreshold * root.scaleFactor) {
                root.backend.step(distance < 0 ? 1 : -1);
            }
        }
    }
}

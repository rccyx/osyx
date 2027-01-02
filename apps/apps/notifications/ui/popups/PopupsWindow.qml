import QtQuick
import QtQuick.Window
import design
import "../card"
import "../tokens"

Window {
    id: root

    required property var arrivals
    required property url picture

    readonly property real unit: Sizes.unit(Qt.size(Screen.width, Screen.height))
    property bool drawn: false
    readonly property bool wanted: arrivals.shown > 0 || leaving.running
    readonly property rect touchable: Qt.rect(cards.x, cards.y, cards.width, Math.max(1, cards.contentHeight))

    title: "notifications"
    flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
    color: "transparent"
    visible: false
    width: (Sizes.spread + Sizes.popupWidth + Sizes.inset) * unit
    height: Screen.height

    onWantedChanged: visible = wanted
    onVisibleChanged: {
        drawn = false;
        if (!visible && wanted)
            comeback.start();
    }

    Connections {
        target: root
        enabled: root.visible && !root.drawn

        function onFrameSwapped() {
            root.drawn = true;
        }
    }

    Timer {
        id: comeback
        interval: Timing.returning
        onTriggered: root.visible = root.wanted
    }

    Timer {
        id: leaving
        interval: Motion.close + Timing.staggered * Motion.stagger
    }

    Connections {
        target: root.arrivals

        function onRowsRemoved() {
            leaving.restart();
        }
    }

    StonePicture {
        id: veins
        cardWidth: cards.width
        source: root.picture
    }

    ListView {
        id: cards
        objectName: "cards"
        x: Sizes.spread * root.unit
        y: Sizes.inset * root.unit
        width: Sizes.popupWidth * root.unit
        height: parent.height - y
        interactive: false
        model: root.arrivals

        delegate: Popup {
            width: cards.width
            stone: veins
            unit: root.unit
            wait: leaving.running ? Motion.close : 0
            crowded: cards.count > 1
            drawn: root.drawn
            onClicked: root.arrivals.click(cardId)
            onDismissed: root.arrivals.dismiss(cardId)
            onHoveredChanged: root.arrivals.hover(cardId, hovered)
        }

        footer: More {
            width: cards.width
            stone: veins
            unit: root.unit
            count: root.arrivals.more
            onClicked: root.arrivals.open_center()
        }

        remove: Leaving {}
    }
}

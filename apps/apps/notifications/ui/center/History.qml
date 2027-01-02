import QtQuick
import design
import "../card"
import "../tokens"

ListView {
    id: root

    required property var history
    required property url picture
    required property real unit
    property bool quick: false
    property bool still: false
    property bool gathering: false
    property bool swept: false
    property Saved lead: null
    readonly property int wait: quick || swept ? 0 : Motion.close

    function hurry() {
        quick = true;
        calm.restart();
    }

    function sweep(row: int) {
        swept = true;
        calm.restart();
        history.remove(row);
    }

    function fold(row: int) {
        gathering = true;
        lead = itemAtIndex(row) as Saved;
        hurry();
        glide.stop();
        history.fold(row);
    }

    function rise(y: real): real {
        return lead && y > lead.y ? height : 0;
    }

    function select(step: int) {
        glide.stop();
        currentIndex = Math.max(0, Math.min(currentIndex + step, count - 1));
    }

    model: history
    cacheBuffer: Math.max(0, height)
    currentIndex: -1
    boundsBehavior: Flickable.StopAtBounds
    highlightFollowsCurrentItem: true
    highlightMoveDuration: Motion.transition
    highlightRangeMode: ListView.ApplyRange
    preferredHighlightBegin: Sizes.spread * unit
    preferredHighlightEnd: height - Sizes.fadeBottom * unit
    keyNavigationEnabled: false

    section.property: "day"

    footer: Item {
        width: root.width
        height: (Sizes.fadeBottom - Sizes.centerGap) * root.unit
    }

    delegate: Saved {
        width: root.width
        stone: veins
        unit: root.unit
        arriving: root.quick && !root.lead
        reach: root.height
        wait: root.wait
        still: root.still
        onClicked: root.history.click(index)
        onDismissed: root.sweep(index)
        onFolded: root.fold(index)
    }

    remove: gathering ? toStack : toSide

    readonly property Transition toSide: Leaving {}
    readonly property Transition toStack: Gathering {}

    Glide {
        id: glide
        view: root
        everywhere: true
    }

    StonePicture {
        id: veins
        cardWidth: root.width - 2 * Sizes.inset * root.unit
        source: root.picture
    }

    Timer {
        id: calm
        interval: Motion.pop
        onTriggered: {
            root.quick = false;
            root.gathering = false;
            root.swept = false;
            root.lead = null;
        }
    }

    Connections {
        target: root.history

        function onRowsAboutToBeInserted() {
            if (!root.history.filled)
                return;
            root.gathering = true;
            root.hurry();
        }

        function onOpenChanged() {
            root.currentIndex = -1;
            glide.stop();
        }
    }

    Keys.onUpPressed: select(-1)
    Keys.onDownPressed: select(1)
    Keys.onReturnPressed: event => {
        if (!event.isAutoRepeat)
            history.click(currentIndex);
    }
    Keys.onEnterPressed: event => {
        if (!event.isAutoRepeat)
            history.click(currentIndex);
    }
    Keys.onDeletePressed: history.remove(currentIndex)
    Keys.onPressed: event => {
        if (event.key === Qt.Key_C && count > 0)
            history.clear();
        else if (event.key === Qt.Key_Backspace)
            history.remove(currentIndex);
        else
            return;
        event.accepted = true;
    }
}

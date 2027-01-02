import QtQuick
import design
import "../tokens"
import "../words"
import "../side"
import "../tabs"

FocusScope {
    id: root

    required property var backend
    required property bool opened
    readonly property var deferred: backend.deferred
    readonly property string page: deferred.hasPlan ? "plan" : deferred.mode

    width: Sizes.width
    height: Sizes.height

    function press(event: var): bool {
        switch (event.key) {
        case Qt.Key_Escape:
            backend.back();
            return true;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            if (!event.isAutoRepeat)
                confirm();
            return true;
        case Qt.Key_Tab:
            deferred.stepMode(1);
            return true;
        case Qt.Key_Backtab:
            deferred.stepMode(-1);
            return true;
        }
        return !deferred.hasPlan && move(event.key);
    }

    function move(key: int): bool {
        switch (key) {
        case Qt.Key_Up:
            climb(-1);
            return true;
        case Qt.Key_Down:
            climb(1);
            return true;
        case Qt.Key_Left:
            side.step(-1);
            return true;
        case Qt.Key_Right:
            side.step(1);
            return true;
        }
        return key >= Qt.Key_0 && key <= Qt.Key_9 && side.type(key - Qt.Key_0);
    }

    function climb(steps: int): void {
        if (!side.turn(steps))
            words.step(steps);
    }

    function confirm(): void {
        if (deferred.hasPlan)
            deferred.cancelPlan();
        else
            backend.activate(words.selection);
    }

    onPageChanged: {
        if (opened)
            split.flickTo(page === "now" ? 0 : 1);
        else
            split.jumpTo(page === "now" ? 0 : 1);
    }
    Component.onCompleted: split.jumpTo(page === "now" ? 0 : 1)
    Keys.onPressed: event => event.accepted = root.press(event)

    Spring {
        id: split
        fine: 0.002
        size: Qt.size(root.width, root.height)
        bounce: Physics.thrown
    }

    HoverHandler {
        id: mouse
        property var last: null

        onPointChanged: {
            const at = point.scenePosition;
            if (last !== null && (last.x !== at.x || last.y !== at.y))
                words.point(at);
            last = Qt.point(at.x, at.y);
        }
    }

    Words {
        id: words
        x: (1 - split.value) * Sizes.alone
        y: Sizes.top
        actions: root.backend.actions
        pending: root.backend.pendingAction
        armed: root.deferred.armedAction
        confirmTime: root.backend.confirmTime
        onPicked: {
            root.backend.takeBack();
            side.leave();
        }
        onPressed: root.backend.activate(words.selection)
    }

    Side {
        id: side
        x: Sizes.side + (1 - split.value) * Sizes.sideTravel
        y: Sizes.top
        deferred: root.deferred
        page: root.page
        opacity: Math.max(0, Math.min(1, split.value * 1.25))
        visible: opacity > 0
        enabled: split.value > 0.5
    }

    Label {
        objectName: "message"
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Sizes.message
        width: parent.width
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        text: root.deferred.message
        color: Colors.accent
        font.pixelSize: Typography.pill
        font.weight: Weight.row
    }

    Tabs {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        mode: root.deferred.mode
        locked: root.deferred.hasPlan
        opened: root.opened
        onPicked: mode => root.deferred.setMode(mode)
    }
}

pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var deferred

    ListView {
        id: list
        objectName: "tasks"
        width: parent.width
        height: Math.max(1, Math.min(Sizes.rows, count)) * Sizes.row
        clip: true
        model: root.deferred.tasks
        currentIndex: root.deferred.taskIndex
        highlightFollowsCurrentItem: false
        keyNavigationEnabled: false
        boundsBehavior: Flickable.StopAtBounds
        onCurrentIndexChanged: {
            if (currentIndex >= 0)
                positionViewAtIndex(currentIndex, ListView.Contain);
        }

        delegate: TaskRow {
            required property var modelData

            width: list.width
            text: modelData.label
            time: root.deferred.elapsed(modelData.started, root.deferred.nowSeconds)
            chosen: root.deferred.task === modelData.id
            onPressed: root.deferred.selectTask(modelData.id)
        }

        Glide {
            view: list
        }

        Label {
            anchors.centerIn: parent
            visible: list.count === 0
            text: "No running tasks"
            color: Colors.alpha(Colors.foreground, Opacity.faint)
            font.pixelSize: Sizes.rowText
            font.weight: Weight.row
        }
    }

    Rectangle {
        readonly property real shown: list.height / Math.max(1, list.contentHeight)

        anchors.left: list.right
        anchors.leftMargin: Metrics.tight
        y: (list.contentY - list.originY) * shown
        width: Sizes.rail
        height: list.height * shown
        radius: width / 2
        visible: list.count > Sizes.rows
        color: Colors.alpha(Colors.foreground, list.moving ? Effects.scrollActive : Effects.scrollIdle)
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        y: list.height + Sizes.under
        spacing: Sizes.pillGap
        visible: list.count > 0

        Pill {
            text: "If it works"
            side: Sizes.pillSide
            rise: Sizes.pillRise
            chosen: root.deferred.outcome === "success"
            onClicked: root.deferred.setOutcome("success")
        }

        Pill {
            text: "If it fails"
            side: Sizes.pillSide
            rise: Sizes.pillRise
            chosen: root.deferred.outcome === "failure"
            onClicked: root.deferred.setOutcome("failure")
        }
    }
}

import QtQuick
import "../tokens"

Item {
    id: root

    objectName: "side"

    required property var deferred
    required property string page
    property string shown: page

    width: Sizes.sideWidth
    height: Sizes.sideHeight

    function step(steps: int): void {
        if (page === "schedule")
            timer.step(steps);
        else if (page === "task")
            deferred.stepTask(steps);
    }

    function turn(steps: int): bool {
        return page === "schedule" && timer.turn(steps);
    }

    function type(digit: int): bool {
        return page === "schedule" && timer.type(digit);
    }

    function leave(): void {
        timer.column = -1;
    }

    onPageChanged: {
        leave();
        if (page !== "now")
            shown = page;
    }

    Page {
        shown: root.shown === "schedule"
        fading: root.opacity > 0

        TimePicker {
            id: timer
            anchors.fill: parent
            deferred: root.deferred
        }
    }

    Page {
        shown: root.shown === "task"
        fading: root.opacity > 0

        Tasks {
            anchors.fill: parent
            deferred: root.deferred
        }
    }

    Page {
        shown: root.shown === "plan"
        fading: root.opacity > 0

        Plan {
            anchors.fill: parent
            deferred: root.deferred
        }
    }
}

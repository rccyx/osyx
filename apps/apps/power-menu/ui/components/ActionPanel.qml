pragma ComponentBehavior: Bound

import QtQuick
import ".."

Item {
    id: panel

    required property bool opened
    required property bool canHibernate
    required property color confirmColor
    required property string pendingAction
    required property string armedAction
    required property bool blocked

    property int current: 0

    signal actionSelected(string action)
    signal downPressed

    readonly property var actions: [
        {
            action: "lock",
            label: "Lock"
        },
        {
            action: "suspend",
            label: "Suspend"
        },
        {
            action: "hibernate",
            label: "Hibernate"
        },
        {
            action: "reboot",
            label: "Reboot"
        },
        {
            action: "shutdown",
            label: "Shutdown"
        }
    ].filter(entry => canHibernate || entry.action !== "hibernate")

    function focusAction(index: int): void {
        if (blocked)
            return;
        const count = actions.length;
        buttons.itemAt((index + count) % count).forceActiveFocus();
    }

    width: Style.spacing.rowWidth
    height: buttonRow.height

    Row {
        id: buttonRow
        spacing: Style.spacing.rowGaps / (panel.actions.length - 1)

        Repeater {
            id: buttons
            model: panel.actions

            ActionButton {
                required property var modelData
                required property int index

                opened: panel.opened
                order: index

                size: (Style.spacing.rowWidth - Style.spacing.rowGaps) / panel.actions.length
                action: modelData.action
                label: modelData.label
                confirmColor: panel.confirmColor
                confirming: panel.pendingAction === modelData.action
                armed: panel.armedAction === modelData.action
                blocked: panel.blocked
                onActionFired: action => panel.actionSelected(action)
                onActiveFocusChanged: if (activeFocus)
                    panel.current = index
                Keys.onLeftPressed: panel.focusAction(index - 1)
                Keys.onRightPressed: panel.focusAction(index + 1)
                Keys.onTabPressed: panel.focusAction(index + 1)
                Keys.onBacktabPressed: panel.focusAction(index - 1)
                Keys.onDownPressed: panel.downPressed()
            }
        }
    }
}

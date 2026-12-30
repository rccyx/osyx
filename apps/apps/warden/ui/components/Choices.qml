pragma ComponentBehavior: Bound

import QtQuick
import "../tokens"

Row {
    id: root

    required property var backend

    spacing: Sizes.choiceGap

    function start(): void {
        buttons.itemAt(buttons.count - 1)?.forceActiveFocus();
    }

    function _step(from: int, by: int): void {
        buttons.itemAt((from + by + buttons.count) % buttons.count).forceActiveFocus();
    }

    Repeater {
        id: buttons
        model: root.backend.choices

        Choice {
            id: choice
            required property int index
            required property string modelData

            objectName: "choice" + index
            text: modelData
            onClicked: root.backend.choose(choice.index)

            Keys.onPressed: event => {
                event.accepted = true;
                if (event.isAutoRepeat)
                    return;
                switch (event.key) {
                case Qt.Key_Left:
                case Qt.Key_Backtab:
                    root._step(choice.index, -1);
                    break;
                case Qt.Key_Right:
                case Qt.Key_Tab:
                    root._step(choice.index, 1);
                    break;
                case Qt.Key_Return:
                case Qt.Key_Enter:
                    root.backend.choose(choice.index);
                    break;
                case Qt.Key_Escape:
                    root.backend.cancel();
                    break;
                default:
                    event.accepted = false;
                }
            }
        }
    }
}

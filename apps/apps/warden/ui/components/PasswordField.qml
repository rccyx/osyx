import QtQuick
import design
import "../tokens"

Field {
    id: root

    required property var backend

    echoMode: TextInput.Password
    inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
    readOnly: backend.busy
    wrong: backend.wrong
    placeholderText: backend.placeholder
    maximumLength: 500
    font.pixelSize: Typography.title
    font.letterSpacing: text.length > 0 ? Sizes.fieldTracking : 0
    opacity: backend.typing ? 1 : 0

    onTextEdited: backend.type()

    Behavior on opacity {
        NumberAnimation {
            duration: Motion.transition
        }
    }

    Keys.onPressed: event => {
        event.accepted = !event.isAutoRepeat;
        if (event.isAutoRepeat)
            return;
        switch (event.key) {
        case Qt.Key_Tab:
        case Qt.Key_Backtab:
            root.backend.toggle();
            break;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            root.backend.submit(root.text);
            break;
        case Qt.Key_Escape:
            root.backend.cancel();
            break;
        case Qt.Key_Backspace:
            if (root.text.length === 0)
                root.backend.back();
            else
                event.accepted = false;
            break;
        default:
            event.accepted = false;
        }
    }

    Connections {
        target: root.backend

        function onRefused() {
            root.clear();
        }
        function onCleared() {
            root.clear();
        }
        function onViewChanged() {
            if (!root.backend.typing)
                root.clear();
        }
    }
}

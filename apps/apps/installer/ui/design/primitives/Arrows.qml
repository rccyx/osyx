import QtQuick
import design
import "../tokens/themes.js" as Themes
import "../../theme/name.js" as Picked

FocusScope {
    id: root

    property bool activatedInCalamares: false

    Binding {
        target: Colors
        property: "palette"
        value: Themes.themes[Picked.name]
    }

    onActivatedInCalamaresChanged: {
        if (activatedInCalamares) {
            Window.window.requestActivate();
            forceActiveFocus();
        }
    }

    Keys.onPressed: event => {
        const forward = event.key === Qt.Key_Down || event.key === Qt.Key_Right;
        if (!forward && event.key !== Qt.Key_Up && event.key !== Qt.Key_Left)
            return;
        const next = (Window.activeFocusItem ?? root).nextItemInFocusChain(forward);
        next.forceActiveFocus(Qt.TabFocusReason);
        const list = next as ListView;
        if (list && list.currentIndex < 0)
            list.currentIndex = 0;
        event.accepted = true;
    }
}

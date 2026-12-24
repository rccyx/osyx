import QtQuick

// arrows move through whatever tab would, enter clicks. lists, sliders and
// text fields take the arrows they need first
FocusScope {
    id: root

    property bool activatedInCalamares: false

    // every page is its own window, so the keyboard has to be handed over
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

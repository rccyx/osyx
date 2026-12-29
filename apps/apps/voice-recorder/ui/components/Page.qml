import QtQuick

Item {
    id: root

    property bool shown: false

    visible: opacity > 0.01
    opacity: ease.value
    scale: 0.975 + 0.025 * ease.value
    enabled: shown

    Ease {
        id: ease
        to: root.shown ? 1 : 0
        speed: root.shown ? 9 : 16
    }
}

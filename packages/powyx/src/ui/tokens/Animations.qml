import QtQuick

QtObject {
    readonly property int fast: 120
    readonly property int normal: 300

    readonly property int easeOut: Easing.OutQuart
    readonly property int dropdown: 460
    readonly property int fade: 270
    readonly property int wheel: 180
    readonly property var dropdownCurve: [0.16, 1, 0.3, 1, 1, 1]
}

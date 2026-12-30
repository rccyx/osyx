pragma Singleton
import QtQuick

QtObject {
    readonly property int move: 420
    readonly property int fade: 220
    readonly property int pulse: 2400
    readonly property int turn: 340
    readonly property int turnRest: 110
    readonly property int shakeStep: 80
    readonly property var curve: [0.22, 1, 0.36, 1, 1, 1]
    readonly property var leave: [0.4, 0, 0.8, 0.4, 1, 1]
}

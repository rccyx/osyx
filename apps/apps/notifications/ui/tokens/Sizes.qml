pragma Singleton
import QtQuick

QtObject {
    readonly property real least: 8.8
    readonly property real most: 26
    readonly property real tallScreen: 108
    readonly property real wideScreen: 192

    readonly property real inset: 3
    readonly property real spread: 5
    readonly property real gap: 1.2
    readonly property real centerTop: 5
    readonly property real centerGap: 2
    readonly property real headingGap: 1.4
    readonly property real popupWidth: 35.5
    readonly property real centerWidth: 41.5

    readonly property real cardHeight: 7.4
    readonly property real cardTop: 1.4
    readonly property real cardSide: 1.8
    readonly property real cardGap: 1.5
    readonly property real moreHeight: 4.4

    readonly property real icon: 3.4
    readonly property real iconRadius: 0.9
    readonly property real letter: 1.4
    readonly property real shotWidth: 7.6
    readonly property real shotHeight: 4.4
    readonly property real shotRadius: 0.8

    readonly property real title: 1.5
    readonly property real titleLine: 2
    readonly property real body: 1.35
    readonly property real bodyLine: 1.8
    readonly property real bodyTop: 0.2
    readonly property real age: 1.2
    readonly property real bar: 0.35
    readonly property real barTop: 0.7

    readonly property real heading: 2
    readonly property real day: 1.3
    readonly property real dayTop: 1.6
    readonly property real dayBottom: 1.6
    readonly property real dayMiddle: 0.8
    readonly property real foldTop: 0.35
    readonly property real dayHeight: dayTop + dayBottom + 2 * dayMiddle
    readonly property real underStep: 0.9
    readonly property real underGap: 0.2
    readonly property real underInset: 0.0225
    readonly property real underFade: 0.18
    readonly property real veil: 108
    readonly property real fold: 1.2
    readonly property real foldSide: 1.3
    readonly property real empty: 1.4

    readonly property real popupTravel: 39
    readonly property real centerTravel: 7
    readonly property real headerTravel: 6
    readonly property real fadeTop: 1.4
    readonly property real fadeBottom: 12
    readonly property real fadeRest: 5

    function unit(screen: size): real {
        return Math.max(least, Math.min(screen.height / tallScreen, screen.width / wideScreen, most));
    }
}

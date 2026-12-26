pragma Singleton
import QtQuick

QtObject {
    readonly property real pointerX: 0.25
    readonly property real pointerY: 0.15
    readonly property real glassSlope: 0.30
    readonly property real glassMidpoint: 0.48
    readonly property real glassTopMix: 0.29
    readonly property real glassMiddleMix: 0.10
    readonly property real glassBottomMix: 0.35
    readonly property real glassTopOpacity: 0.53
    readonly property real glassMiddleOpacity: 0.39
    readonly property real glassBottomOpacity: 0.36
    readonly property real sheenX: 0.10
    readonly property real sheenRadius: 0.85
    readonly property real sheenOpacity: 0.16
    readonly property real glowRadius: 0.75
    readonly property real glowMix: 0.60
    readonly property real glowOpacity: 0.40
    readonly property real glowMidpoint: 0.35
    readonly property real glowMiddleOpacity: 0.16
    readonly property real rimMidpoint: 0.45
    readonly property real rimTopSelected: 0.60
    readonly property real rimMiddleSelected: 0.45
    readonly property real rimBottomSelected: 0.30
    readonly property real rimTop: 0.30
    readonly property real rimMiddle: 0.20
    readonly property real rimBottom: 0.08
    readonly property real rimStroke: 1.0
    readonly property real brightRimTopSelected: 0.85
    readonly property real brightRimMiddleSelected: 0.72
    readonly property real brightRimBottomSelected: 0.55
    readonly property real brightRimTop: 0.43
    readonly property real brightRimMiddle: 0.35
    readonly property real brightRimBottom: 0.17
    readonly property real brightRimStroke: 1.15
    readonly property real brightGlowInset: 2
    readonly property real fieldIdle: 0.25
    readonly property real fieldFocused: 0.50
    readonly property real indicatorOpacity: 0.4
    readonly property real scrollIdle: 0.18
    readonly property real scrollActive: 0.45
}

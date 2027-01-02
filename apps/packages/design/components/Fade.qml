import QtQuick

ShaderEffect {
    property var source
    property real start: 0
    property real end: 0
    property real rest: 0
    readonly property real extent: height

    fragmentShader: Qt.resolvedUrl("../generated/fade.frag.qsb")
}

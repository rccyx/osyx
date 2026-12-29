import QtQuick
import Qt5Compat.GraphicalEffects

Item {
    id: root

    required property string name
    required property color color

    Image {
        id: picture
        anchors.fill: parent
        source: root.name === "" ? "" : "qrc:/icons/" + root.name + ".svg"
        sourceSize: Qt.size(Math.ceil(width * 2), Math.ceil(height * 2))
        fillMode: Image.PreserveAspectFit
        visible: false
    }

    ColorOverlay {
        anchors.fill: picture
        source: picture
        color: root.color
    }
}

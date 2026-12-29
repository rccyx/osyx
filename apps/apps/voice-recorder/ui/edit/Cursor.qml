import QtQuick
import design

Item {
    id: root

    property bool headOnly: false

    Rectangle {
        x: -1
        y: -6
        width: 2
        height: root.height + 6
        radius: 1
        color: Colors.accent
        visible: !root.headOnly
    }
    Rectangle {
        x: -7
        y: -17
        width: 14
        height: 14
        radius: 7
        antialiasing: true
        color: Colors.accent
    }
}

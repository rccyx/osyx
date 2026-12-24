import QtQuick
import "design/primitives"
import "design/tokens"

Arrows {
    id: root

    property int seconds: 0

    function onActivate(): void {
        activatedInCalamares = true;
        clock.start();
    }

    function onLeave(): void {
        activatedInCalamares = false;
        clock.stop();
    }

    function elapsed(total: int): string {
        const hours = Math.floor(total / 3600);
        const minutes = Math.floor(total % 3600 / 60);
        return hours > 0 ? qsTr("%1 h %2 min").arg(hours).arg(minutes) : qsTr("%1 min").arg(minutes);
    }

    Timer {
        id: clock
        interval: 1000
        repeat: true
        onTriggered: root.seconds += 1
    }

    Image {
        anchors.fill: parent
        source: "theme/background.png"
        fillMode: Image.PreserveAspectCrop
    }

    Column {
        anchors.centerIn: parent
        spacing: 18

        Image {
            anchors.horizontalCenter: parent.horizontalCenter
            source: "logo.png"
            width: 72
            height: 72
            sourceSize.width: 2 * width
            sourceSize.height: 2 * height

            SequentialAnimation on opacity {
                running: root.activatedInCalamares
                loops: Animation.Infinite
                NumberAnimation {
                    from: 1
                    to: 0.55
                    duration: 1600
                    easing.type: Easing.InOutSine
                }
                NumberAnimation {
                    from: 0.55
                    to: 1
                    duration: 1600
                    easing.type: Easing.InOutSine
                }
            }
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter

            Text {
                text: qsTr("Installing OSyx")
                color: Colors.foreground
                font.family: Typography.display
                font.pixelSize: Typography.heading
                font.letterSpacing: Typography.headingTracking
                font.weight: Typography.headingWeight
            }
            Text {
                text: "."
                color: Colors.accent
                font.family: Typography.display
                font.pixelSize: Typography.heading
                font.weight: Typography.headingWeight
            }
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: qsTr("Running for %1. Keep it plugged in and online.").arg(root.elapsed(root.seconds))
            color: Colors.alpha(Colors.muted, 0.8)
            font.family: Typography.text
            font.pixelSize: Typography.note
        }

        // the module behind this is only there once calamares has loaded it
        Loader {
            anchors.horizontalCenter: parent.horizontalCenter
            active: root.activatedInCalamares
            source: "install.qml"
        }
    }
}

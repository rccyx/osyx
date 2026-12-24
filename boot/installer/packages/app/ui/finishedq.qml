import QtQuick
import io.calamares.core 1.0
import io.calamares.ui 1.0
import "design/primitives"
import "design/tokens"

Page {
    id: root

    // the apps that didn't install, each with the command that gets it
    property var missing: []
    property string code

    function onActivate(): void {
        missing = Global.value("missing") ?? [];
        code = Global.value("enrollCode") ?? "";
    }

    eyebrow: config.failed ? qsTr("Install stopped") : qsTr("Done")
    title: config.failed ? qsTr("Something went wrong") : qsTr("OSyx is ready")
    backVisible: false
    nextText: config.failed ? qsTr("Close") : qsTr("Restart")
    nextActive: true
    advance: () => {
        if (!config.failed)
            config.doRestart(true);
        ViewManager.quit();
    }

    Column {
        width: parent.width
        spacing: Spacing.gap
        visible: !config.failed

        Note {
            text: qsTr("<b>One more step, only this once.</b> Take a photo of this page, you need the code after the restart.")
        }
        Note {
            text: qsTr("1. Take the USB stick out and restart.")
        }
        Note {
            text: qsTr("2. On the blue screen, pick <b>Enroll MOK</b>, <b>Continue</b>, <b>Yes</b>.")
        }
        Note {
            text: qsTr("3. Type this code:")
        }

        Glass {
            width: parent.width
            height: 72

            Text {
                anchors.centerIn: parent
                text: root.code
                color: Colors.foreground
                font.family: Typography.mono
                font.pixelSize: Typography.code
                font.letterSpacing: Typography.codeTracking
            }
        }

        Note {
            text: qsTr("4. Pick <b>Reboot</b>.")
        }
        Note {
            text: qsTr("After that your computer opens the disk by itself and you just log in. You won't see the blue screen again.")
        }

        Note {
            visible: root.missing.length > 0
            text: qsTr("<b>These apps didn't install.</b> Once you're logged in, open a terminal, type <b>cd ~/osyx/provisioning</b>, then run the line for each app you want.")
        }

        Pane {
            visible: root.missing.length > 0
            width: parent.width
            height: Math.min(root.missing.length, 4) * Spacing.rowHeight + Spacing.gap
            model: root.missing
            delegate: Item {
                id: app
                required property var modelData
                width: ListView.view.width
                height: Spacing.rowHeight

                Text {
                    anchors.left: parent.left
                    anchors.leftMargin: Spacing.inset
                    anchors.verticalCenter: parent.verticalCenter
                    text: app.modelData.title
                    color: Colors.foreground
                    font.family: Typography.text
                    font.pixelSize: Typography.body
                }
                Text {
                    anchors.right: parent.right
                    anchors.rightMargin: Spacing.inset
                    anchors.verticalCenter: parent.verticalCenter
                    text: app.modelData.command
                    color: Colors.alpha(Colors.foreground, 0.8)
                    font.family: Typography.mono
                    font.pixelSize: Typography.detail
                }
            }
        }
    }

    Column {
        width: parent.width
        spacing: Spacing.gap
        visible: config.failed

        Note {
            warning: true
            text: config.failureMessage
        }

        Pane {
            visible: config.failureDetails.length > 0
            width: parent.width
            height: 280
            model: 1
            delegate: Text {
                width: ListView.view.width - 2 * Spacing.inset
                x: Spacing.inset
                text: config.failureDetails
                wrapMode: Text.Wrap
                color: Colors.alpha(Colors.foreground, 0.8)
                font.family: "monospace"
                font.pixelSize: Typography.detail
            }
        }

        Note {
            text: qsTr("The full log is at %1.").arg(ViewManager.logFilePath)
        }
    }
}

import QtQuick
import "design/primitives"
import "design/tokens"

Page {
    // calamares writes sentences here, the row only needs the answer
    function plain(message: string): string {
        const zone = message.match(/timezone to (.+?)\.(<br\/>|$)/i);
        if (zone)
            return zone[1];
        const layout = message.match(/layout has been set to (.+)\.$/);
        return layout ? layout[1].replace("/Default", "").replace("/", ", ") : message;
    }

    eyebrow: qsTr("Summary")
    title: qsTr("Ready to install")
    nextText: qsTr("Install")

    Column {
        width: parent.width
        spacing: Spacing.gap

        Pane {
            width: parent.width
            height: 320
            list.activeFocusOnTab: false
            model: config.summaryModel
            delegate: Item {
                required property string title
                required property string message
                readonly property string brief: plain(message)
                width: ListView.view.width
                height: message.length > 0 ? entry.implicitHeight + Spacing.gap : 0
                visible: message.length > 0

                Column {
                    id: entry
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.leftMargin: Spacing.inset
                    anchors.rightMargin: Spacing.inset
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2

                    Text {
                        text: title.toUpperCase()
                        color: Colors.alpha(Colors.muted, 0.7)
                        font.family: Typography.display
                        font.pixelSize: Typography.eyebrow
                        font.letterSpacing: Typography.eyebrowTracking
                    }
                    Text {
                        width: parent.width
                        text: brief
                        textFormat: Text.StyledText
                        elide: Text.ElideRight
                        color: Colors.foreground
                        font.family: Typography.text
                        font.pixelSize: Typography.body
                    }
                }
            }
        }

        Note {
            warning: true
            text: qsTr("There's no going back after this. Make sure you saved the recovery key.")
        }
        Note {
            text: qsTr("OSyx builds its software stack on this computer, so it can take over an hour. Keep it plugged in and online.")
        }
    }
}

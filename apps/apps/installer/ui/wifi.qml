import QtQuick
import "design/primitives"
import "design/tokens"

Page {
    id: page

    property string ssid
    property bool secure: false

    // the network needs a few seconds after boot, so say nothing before that
    property bool settled: false

    function onActivate() {
        patience.start();
    }

    function onLeave() {
        settled = true;
    }

    eyebrow: settled ? qsTr("Network") : ""
    footerVisible: settled
    backVisible: false
    title: !settled ? "" : config.online ? qsTr("You're online") : qsTr("Connect to the internet")

    Timer {
        id: patience
        interval: 6000
        onTriggered: page.settled = true
    }

    Column {
        visible: page.settled
        width: parent.width
        spacing: Spacing.gap

        Note {
            text: config.online ? qsTr("The install has what it needs. Continue when you're ready.") : qsTr("OSyx is downloaded and built while it installs, so it needs the internet the whole way through. Pick a network.")
        }

        Pane {
            width: parent.width
            height: 300
            label: config.scanning ? qsTr("Looking for networks") : qsTr("Networks")
            model: config.networks
            delegate: Choice {
                required property var modelData
                text: modelData.ssid
                detail: (modelData.active ? qsTr("Connected") + "  ·  " : "") + (modelData.secure ? qsTr("Secured") : qsTr("Open")) + "  ·  " + modelData.signal + "%"
                selected: page.ssid === modelData.ssid
                onClicked: {
                    if (config.joining)
                        return;
                    config.clear();
                    page.ssid = modelData.ssid;
                    if (modelData.active) {
                        page.secure = false;
                        return;
                    }
                    page.secure = modelData.secure;
                    password.text = "";
                    if (!modelData.secure)
                        config.join(modelData.ssid, "");
                    else
                        password.forceActiveFocus();
                }
            }
        }

        Row {
            width: parent.width
            spacing: Spacing.gap
            visible: page.secure && page.ssid.length > 0

            Field {
                id: password
                width: parent.width - join.width - Spacing.gap
                secret: true
                placeholderText: qsTr("Password for %1").arg(page.ssid)
                wrong: config.error.length > 0
                onAccepted: {
                    if (text.length > 0)
                        config.join(page.ssid, text);
                }
                Keys.onEscapePressed: config.cancel()
            }

            Action {
                id: join
                text: config.joining ? qsTr("Connecting…") : qsTr("Join")
                active: password.text.length > 0 && !config.joining
                onClicked: config.join(page.ssid, password.text)
            }
        }

        Row {
            spacing: Spacing.gap

            Action {
                text: config.joining ? qsTr("Cancel") : qsTr("Look again")
                active: config.joining || !config.scanning
                onClicked: {
                    if (config.joining)
                        config.cancel();
                    else
                        config.scan();
                }
            }
        }

        Note {
            visible: config.error.length > 0
            warning: true
            text: config.error
        }
    }
}

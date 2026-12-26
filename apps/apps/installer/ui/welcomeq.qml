import QtQuick
import io.calamares.ui 1.0
import "design/primitives"
import "design/tokens"

Page {
    id: page

    readonly property bool failing: failures.count > 0

    eyebrow: failing ? qsTr("Install OSyx") : ""
    title: failing ? qsTr("This machine can't run OSyx") : ""
    footerVisible: false

    function onActivate() {
        Qt.callLater(pass);
    }

    function pass() {
        if (ViewManager.currentStepIndex === 0 && ViewManager.nextEnabled)
            ViewManager.next();
    }

    Connections {
        target: ViewManager
        function onNextEnabledChanged() {
            Qt.callLater(page.pass);
        }
    }

    Column {
        width: parent.width
        spacing: Spacing.gap

        Repeater {
            id: failures
            model: config.unsatisfiedRequirements

            Column {
                id: failure
                required property string name
                required property string negatedText
                required property bool mandatory
                width: parent.width
                spacing: Spacing.section

                Note {
                    warning: failure.mandatory
                    text: failure.negatedText
                }
                Loader {
                    active: failure.name === "osyx-chip"
                    visible: active
                    source: "firmware.qml"
                }
            }
        }
    }
}

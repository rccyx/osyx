import QtQuick
import design
import "design/primitives"
import "design/tokens"

Page {
    id: page

    eyebrow: qsTr("Account")
    title: qsTr("Make your account")
    nextActive: config.ready

    Component.onCompleted: config.hostname = "osyx"

    function onActivate() {
        Qt.callLater(() => name.forceActiveFocus());
    }

    Column {
        width: parent.width
        spacing: Spacing.gap

        Note {
            text: qsTr("Pick the password you log in with.")
        }

        Item {
            width: 1
            height: Spacing.gap
        }

        Field {
            id: name
            width: parent.width
            focus: true
            placeholderText: qsTr("Username")
            inputMethodHints: Qt.ImhLowercaseOnly | Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            wrong: config.loginNameStatus.length > 0
            onTextEdited: {
                config.loginName = text;
                config.fullName = text;
            }
        }

        Field {
            width: parent.width
            secret: true
            placeholderText: qsTr("Account password, at least 6 characters")
            onTextEdited: config.userPassword = text
        }

        Field {
            id: again
            width: parent.width
            secret: true
            placeholderText: qsTr("Account password, again")
            wrong: text.length > 0 && config.userPasswordValidity === 2
            onTextEdited: config.userPasswordSecondary = text
            onAccepted: {
                if (config.ready)
                    page.advance();
            }
        }

        Note {
            warning: true
            text: config.loginNameStatus || (again.text.length > 0 && config.userPasswordValidity !== 0 ? config.userPasswordMessage : "")
        }
    }
}

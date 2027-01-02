import QtQuick
import QtQuick.Window
import design
import "center"
import "popups"

QtObject {
    id: root

    required property var arrivals
    required property var history
    required property var theme
    required property var stone

    readonly property Window popups: PopupsWindow {
        arrivals: root.arrivals
        picture: root.stone.picture
    }
    readonly property Window center: CenterWindow {
        history: root.history
        picture: root.stone.picture
    }

    readonly property Binding palette: Binding {
        target: Colors
        property: "palette"
        value: root.theme.colors
    }
}

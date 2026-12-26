import QtQuick
import io.calamares.ui 1.0
import "design/primitives"
import "design/tokens"

Page {
    id: page

    property bool picked: false

    eyebrow: qsTr("Keyboard")
    title: qsTr("Choose your keyboard")
    contentWidth: Spacing.wideWidth
    nextActive: picked
    retreat: () => {
        ViewManager.back();
        ViewManager.back();
    }

    Component.onCompleted: {
        layouts.list.forceActiveFocus();
    }

    Row {
        width: parent.width
        spacing: Spacing.gap

        Finder {
            id: layouts
            width: (parent.width - Spacing.gap) * 0.55
            height: 400
            label: qsTr("Layout")
            roles: ["label"]
            source: config.keyboardLayoutsModel
            // xkb's slot for a layout file someone wrote by hand, a new system has none
            hiddenKey: "custom"
            delegate: Choice {
                required property var modelData
                text: modelData.label
                selected: page.picked && modelData.row === config.keyboardLayoutsModel.currentIndex
                onClicked: {
                    config.keyboardLayoutsModel.currentIndex = modelData.row;
                    variants.query = "";
                    page.picked = true;
                }
            }
        }

        Finder {
            id: variants
            width: (parent.width - Spacing.gap) * 0.45
            height: 400
            label: qsTr("Variant")
            roles: ["label"]
            source: config.keyboardVariantsModel
            delegate: Choice {
                required property var modelData
                text: modelData.label
                selected: modelData.row === config.keyboardVariantsModel.currentIndex
                onClicked: config.keyboardVariantsModel.currentIndex = modelData.row
            }
        }
    }
}

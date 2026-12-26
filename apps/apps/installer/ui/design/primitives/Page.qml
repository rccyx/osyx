import QtQuick
import io.calamares.ui 1.0
import design
import "../tokens"

Arrows {
    id: root

    property string eyebrow
    property string title
    property real contentWidth: Spacing.contentWidth
    property string nextText: qsTr("Continue")
    property bool nextActive: ViewManager.nextEnabled
    property bool backVisible: true
    property bool footerVisible: true
    property var advance: () => ViewManager.next()
    property var retreat: () => ViewManager.back()
    default property alias content: body.data
    readonly property int screens: 5
    readonly property int screen: Math.max(0, ViewManager.currentStepIndex - (ViewManager.currentStepIndex > 1 ? 2 : 1))

    Image {
        anchors.fill: parent
        source: "../../theme/background.png"
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        cache: true
    }

    Column {
        id: column
        width: Math.min(root.contentWidth, root.width - 2 * Spacing.section)
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.verticalCenter: parent.verticalCenter
        anchors.verticalCenterOffset: -Spacing.footer / 2
        spacing: Spacing.section

        Column {
            width: parent.width
            spacing: Spacing.headingGap

            Text {
                text: root.eyebrow.toUpperCase()
                visible: root.eyebrow.length > 0
                color: Colors.alpha(Colors.muted, 0.75)
                font.family: Typography.display
                font.pixelSize: Typography.eyebrow
                font.letterSpacing: Typography.eyebrowTracking
                font.weight: Font.Medium
            }

            Row {
                visible: root.title.length > 0

                Text {
                    text: root.title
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
        }

        Item {
            id: body
            width: parent.width
            height: childrenRect.height
        }
    }

    Item {
        visible: root.footerVisible
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: Spacing.footer
        height: Metrics.buttonHeight

        Image {
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
            source: "../../logo.png"
            width: Spacing.logo * 0.6
            height: width
            sourceSize.width: 2 * width
            sourceSize.height: 2 * height
            opacity: 0.85
        }

        Row {
            anchors.centerIn: parent
            spacing: Spacing.headingGap

            Repeater {
                model: root.screens

                Rectangle {
                    required property int index
                    readonly property bool current: index === root.screen
                    width: current ? Metrics.activeDot : Metrics.dotSize
                    height: Metrics.dotSize
                    radius: height / 2
                    color: current ? Colors.accent : Colors.alpha(Colors.foreground, Effects.indicatorOpacity)

                    Behavior on width {
                        NumberAnimation {
                            duration: Motion.transition
                            easing.type: Easing.OutCubic
                        }
                    }
                }
            }
        }

        Row {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            spacing: Spacing.gap

            Action {
                text: qsTr("Back")
                visible: root.backVisible
                onClicked: root.retreat.call()
            }

            Action {
                text: root.nextText
                primary: true
                active: root.nextActive
                onClicked: root.advance.call()
            }
        }
    }
}

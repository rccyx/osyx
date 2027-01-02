import QtQuick
import design
import "../card"
import "../tokens"

Follower {
    id: root

    required property int cardId
    required property string title
    required property string body
    required property string icon
    required property url picture
    required property string letter
    required property string age
    required property bool urgent
    required property bool measured
    required property int progress
    required property Image stone
    required property real unit
    required property bool crowded
    required property bool drawn
    property bool entered: false
    readonly property alias hovered: card.hovered
    signal clicked
    signal dismissed

    function enter() {
        if (!drawn || entered)
            return;
        entered = true;
        patience.duration = wait + (crowded ? Motion.transition / 2 : 0);
        entrance.start();
    }

    mark: "card"
    pace: Motion.open
    height: card.implicitHeight + Sizes.gap * unit

    Swipe {
        anchors.fill: parent
        onAway: root.dismissed()

        Card {
            id: card
            objectName: "card"
            x: Sizes.popupTravel * root.unit
            width: parent.width
            height: implicitHeight
            opacity: 0
            popup: true
            title: root.title
            body: root.body
            icon: root.icon
            picture: root.picture
            letter: root.letter
            age: root.age
            urgent: root.urgent
            measured: root.measured
            progress: root.progress
            stone: root.stone
            unit: root.unit
            onClicked: root.clicked()
        }
    }

    SequentialAnimation {
        id: entrance

        PauseAnimation {
            id: patience
        }
        ParallelAnimation {
            NumberAnimation {
                target: card
                property: "x"
                to: 0
                duration: Motion.open
                easing.type: Curve.out
            }
            NumberAnimation {
                target: card
                property: "opacity"
                to: 1
                duration: Motion.open
                easing.type: Curve.enter
            }
        }
    }

    Component.onCompleted: enter()
    onDrawnChanged: enter()
}

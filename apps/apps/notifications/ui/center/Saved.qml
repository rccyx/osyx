import QtQuick
import design
import "../card"
import "../tokens"

Follower {
    id: root

    required property int index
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
    required property int under
    required property int depth
    required property bool opened
    required property Image stone
    required property real unit
    required property bool arriving
    property real tuck: 0
    readonly property int place: Math.min(depth, 2)
    readonly property real foot: y + pile.y + pile.height
    readonly property bool selected: ListView.isCurrentItem
    readonly property bool leading: opened && ListView.previousSection === ListView.section
    readonly property real heading: Sizes.dayHeight * unit
    signal clicked
    signal dismissed
    signal folded

    function stacked(top: Saved): real {
        return top.foot + place * Sizes.underStep * unit - pile.y - pile.height;
    }

    function gather() {
        const top = (ListView.view as History).lead;
        if (top)
            spring.pullTo(stacked(top) - y);
    }

    function unpack() {
        const top = ListView.view.itemAtIndex(index - depth) as Saved;
        if (!top)
            return;
        tuck = place;
        pile.opacity = 0;
        seen = stacked(top);
        unpacking.start();
    }

    mark: "card"
    springy: true
    z: -depth
    height: pile.y + card.implicitHeight + (Sizes.centerGap + (under > 0 ? under * Sizes.underStep + Sizes.underGap : 0)) * unit

    Swipe {
        anchors.fill: parent
        onAway: root.dismissed()

        Item {
            id: pile
            x: Sizes.inset * root.unit
            y: root.leading ? root.heading : 0
            width: parent.width - 2 * x
            height: card.implicitHeight
            scale: 1 - 2 * Sizes.underInset * root.tuck
            transformOrigin: Item.Bottom

            transform: Translate {
                id: aside
            }

            Repeater {
                id: slabs

                property int kept: 0
                property real shown: root.under > 0 ? 1 : 0

                model: shown > 0 ? kept : 0

                Behavior on shown {
                    NumberAnimation {
                        duration: Motion.pop
                        easing.type: Curve.out
                    }
                }

                Slab {
                    required property int index
                    readonly property int place: index + 1

                    z: -place
                    x: place * Sizes.underInset * pile.width
                    y: pile.height - height + place * Sizes.underStep * root.unit
                    width: pile.width - 2 * x
                    height: Sizes.cardHeight * root.unit
                    opacity: slabs.shown * (1 - place * Sizes.underFade)
                    enabled: false
                    stone: root.stone
                    unit: root.unit
                }
            }

            Card {
                id: card
                objectName: "card"
                width: parent.width
                height: implicitHeight
                title: root.title
                body: root.body
                icon: root.icon
                picture: root.picture
                letter: root.letter
                age: root.age
                urgent: root.urgent
                selected: root.selected
                measured: root.measured
                progress: root.progress
                stone: root.stone
                unit: root.unit
                onClicked: root.clicked()
            }
        }
    }

    Label {
        x: (Sizes.inset + 0.4) * root.unit
        y: pile.y - root.heading + Sizes.dayTop * root.unit
        opacity: root.leading ? 1 : 0
        visible: opacity > 0
        text: root.age
        color: Colors.muted
        font.pixelSize: Sizes.day * root.unit
        font.weight: Weight.title

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Curve.out
            }
        }
    }

    Pill {
        objectName: "less"
        anchors.right: parent.right
        anchors.rightMargin: Sizes.inset * root.unit
        y: pile.y - root.heading + (Sizes.dayTop + Sizes.dayMiddle) * root.unit - height / 2
        opacity: root.opened ? 1 : 0
        visible: opacity > 0
        enabled: root.opened
        text: "Show less"
        unit: root.unit
        onClicked: root.folded()

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Curve.out
            }
        }
    }

    ParallelAnimation {
        id: entrance

        NumberAnimation {
            target: aside
            property: "x"
            to: 0
            duration: Motion.pop
            easing.type: Curve.enter
        }
        NumberAnimation {
            target: pile
            property: "opacity"
            to: 1
            duration: Motion.transition
            easing.type: Curve.enter
        }
    }

    ParallelAnimation {
        id: unpacking

        NumberAnimation {
            target: root
            property: "tuck"
            to: 0
            duration: Motion.pop
            easing.type: Curve.out
        }
        NumberAnimation {
            target: pile
            property: "opacity"
            to: 1
            duration: Motion.transition
            easing.type: Curve.out
        }
    }

    onUnderChanged: if (under > 0)
        slabs.kept = under
    onLeadingChanged: if (!still && placed === mark) {
        seen += leading ? -heading : heading;
        chase();
    }
    onLanded: {
        if (arriving && depth > 0)
            unpack();
        else
            seen += (ListView.view as History).rise(y);
    }
    Component.onCompleted: {
        slabs.kept = under;
        if (!arriving || depth > 0)
            return;
        aside.x = Sizes.centerTravel * unit;
        pile.opacity = 0;
        entrance.start();
    }
}

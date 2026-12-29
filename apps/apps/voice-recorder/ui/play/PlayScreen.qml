import QtQuick
import design
import voice
import "../components"
import "../tokens"

Page {
    id: root

    required property var library
    required property var player
    required property real pixel
    signal back
    signal edited
    signal removed
    signal closed

    readonly property var recording: library.open
    property real zoom: 1

    function begin(): void {
        zoom = 1;
        near.jump(1);
        player.begin();
        clock.sync();
    }

    function zoomBy(factor: real): void {
        zoom = tape.within_reach(zoom * factor);
    }

    function press(event: var): bool {
        switch (event.key) {
        case Qt.Key_Space:
        case Qt.Key_Return:
        case Qt.Key_Enter:
            player.toggle();
            return true;
        case Qt.Key_Left:
            player.jump(player.position() - 5);
            return true;
        case Qt.Key_Right:
            player.jump(player.position() + 5);
            return true;
        case Qt.Key_Plus:
        case Qt.Key_Equal:
            zoomBy(0.7);
            return true;
        case Qt.Key_Minus:
            zoomBy(1 / 0.7);
            return true;
        case Qt.Key_S:
            player.next_speed();
            return true;
        case Qt.Key_E:
            root.edited();
            return true;
        case Qt.Key_R:
            heading.begin();
            return true;
        case Qt.Key_D:
            root.removed();
            return true;
        case Qt.Key_Escape:
            root.back();
            return true;
        }
        return false;
    }

    Ticker {
        id: clock
        moving: root.shown && root.player.playing
        rate: root.player.speed

        function read(): real {
            return root.player.position();
        }
    }

    Connections {
        target: root.player
        function onJumped() {
            clock.sync();
        }
    }

    WaveGestures {
        anchors.fill: parent
        onZoomed: factor => root.zoomBy(factor)
        onMoved: pixels => root.player.jump(root.player.position() + tape.seconds_in(pixels))
    }

    Item {
        y: (root.height - height) / 2
        width: root.width
        height: Spacing.height

        Heading {
            id: heading
            width: parent.width
            name: root.recording.name
            date: root.recording.date
            onBack: root.back()
            onRenamed: name => root.library.rename(root.library.open_row(), name)
            onClosed: root.closed()
        }

        Row {
            anchors.right: parent.right
            anchors.rightMargin: Spacing.edge
            y: Spacing.iconTop
            spacing: Spacing.iconGap

            IconButton {
                icon: "scissors"
                size: 17
                onClicked: root.edited()
            }
            IconButton {
                icon: "trash"
                size: 17
                hot: Red.color
                onClicked: root.removed()
            }
        }

        Tape {
            id: tape
            x: Spacing.tapeInset
            y: Spacing.waveTop
            width: parent.width - 2 * Spacing.tapeInset
            height: Spacing.waveHeight
            levels: root.recording.wave
            seconds: clock.value
            zoom: near.value
            accent: Colors.accent
            muted: Colors.muted
            pixel: root.pixel

            Ease {
                id: near
                to: root.zoom
            }

            HoverHandler {
                cursorShape: scrub.active ? Qt.ClosedHandCursor : Qt.OpenHandCursor
            }

            DragHandler {
                id: scrub
                property real origin: 0
                property bool resume: false
                target: null
                yAxis.enabled: false
                onActiveChanged: {
                    if (active) {
                        resume = root.player.playing;
                        origin = root.player.position();
                        root.player.pause();
                    } else if (resume) {
                        root.player.toggle();
                    }
                }
                onActiveTranslationChanged: if (active)
                    root.player.jump(origin - tape.seconds_in(activeTranslation.x))
            }
        }

        Playhead {}

        Digits {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.digitsTop
            seconds: clock.value
        }

        Label {
            x: parent.width / 2 - Spacing.besideButton - width / 2
            y: Spacing.buttonLine - height / 2
            text: Time.length(root.recording.seconds)
            color: Colors.muted
            opacity: 0.65
            font.pixelSize: Sizes.body
        }

        RoundButton {
            anchors.horizontalCenter: parent.horizontalCenter
            y: Spacing.buttonLine - height / 2
            face: root.player.playing ? "pause" : "play"
            onClicked: root.player.toggle()
        }

        Speeds {
            x: parent.width / 2 + 74
            y: Spacing.buttonLine - height / 2
            player: root.player
        }
    }
}

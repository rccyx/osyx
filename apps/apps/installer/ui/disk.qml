import QtQuick
import QtQuick.Controls
import io.calamares.ui 1.0
import design
import "design/primitives"
import "design/tokens"

Page {
    id: page

    property bool locking: false
    property bool confirming: false
    property bool scanning: false
    readonly property bool roomy: current !== null && current.empty > 0
    readonly property bool wiping: config.mode === "erase"
    readonly property string systems: current ? current.systems.join(", ") : ""
    readonly property bool taken: current !== null && !current.blank
    readonly property var current: config.disk >= 0 && config.disk < config.disks.length ? config.disks[config.disk] : null

    eyebrow: locking ? qsTr("Recovery key") : qsTr("Disk")
    title: locking ? qsTr("Save your recovery key") : qsTr("Where should OSyx go")
    contentWidth: Spacing.wideWidth
    nextActive: config.placed
    advance: () => {
        if (locking)
            ViewManager.next();
        else
            locking = true;
    }
    retreat: () => {
        if (locking)
            locking = false;
        else
            ViewManager.back();
    }

    Shortcut {
        sequence: "C"
        enabled: page.locking
        onActivated: page.scanning = !page.scanning
    }

    function contents(disk: var, picked: bool): string {
        if (picked && config.mode === "erase")
            return qsTr("OSyx, the whole disk");
        const found = disk.systems.length > 0 ? disk.systems.join(", ") : "";
        if (picked && config.mode === "empty")
            return [found, qsTr("OSyx %1").arg(config.format(config.size, 1))].filter(Boolean).join(" + ");
        return found || (disk.blank ? qsTr("Empty") : qsTr("No system found"));
    }

    Item {
        width: parent.width
        height: locking ? lock.height : place.height
        Column {
            id: place
            width: parent.width
            spacing: Spacing.section
            visible: !page.locking

            Note {
                visible: config.loading
                text: qsTr("Looking at your disks…")
            }

            Note {
                visible: !config.loading && config.disks.length === 0
                warning: true
                text: qsTr("No disk was found to install on.")
            }

            Flow {
                width: parent.width
                spacing: Spacing.gap
                visible: !config.loading

                Repeater {
                    model: config.disks

                    Tile {
                        required property int index
                        required property var modelData
                        width: 240
                        height: 120
                        selected: config.disk === index
                        onClicked: {
                            page.confirming = false;
                            config.disk = index;
                        }

                        Column {
                            anchors.fill: parent
                            anchors.margins: Spacing.inset
                            spacing: 4

                            Text {
                                width: parent.width
                                text: modelData.name
                                elide: Text.ElideRight
                                color: Colors.foreground
                                font.family: Typography.display
                                font.pixelSize: Typography.row
                                font.weight: Font.DemiBold
                            }
                            Text {
                                text: config.format(modelData.capacity) + "  ·  " + modelData.node
                                color: Colors.alpha(Colors.muted, 0.8)
                                font.family: Typography.text
                                font.pixelSize: Typography.detail
                            }
                            Text {
                                width: parent.width
                                text: page.contents(modelData, config.disk === index)
                                elide: Text.ElideRight
                                color: Colors.alpha(Colors.muted, 0.6)
                                font.family: Typography.text
                                font.pixelSize: Typography.detail
                            }
                        }
                    }
                }
            }

            Column {
                width: parent.width
                spacing: Spacing.gap
                visible: page.current !== null
                Note {
                    visible: page.current !== null && page.current.blank && page.current.erasable
                    text: qsTr("Nothing on this disk yet, so OSyx uses all of it.")
                }
                Note {
                    visible: page.current !== null && !page.current.erasable && !page.roomy
                    warning: true
                    text: qsTr("OSyx can't go on this disk. It needs at least %1, and nothing on the disk can be in use.").arg(config.format(config.smallest))
                }
                Note {
                    visible: page.taken && page.current.erasable && !page.roomy && !page.wiping
                    text: qsTr("This disk doesn't have %1 of empty space. To keep %2, free some up first and start again.").arg(config.format(config.smallest)).arg(page.systems || qsTr("what's on it")) + (page.systems.includes("Windows") ? " " + qsTr("You can do that in Disk Management.") : "")
                }

                Glass {
                    width: parent.width
                    height: 132
                    visible: page.roomy && !page.wiping

                    Column {
                        anchors.fill: parent
                        anchors.margins: Spacing.inset
                        spacing: Spacing.gap

                        Text {
                            text: qsTr("OSyx gets %1").arg(config.format(config.size, 1))
                            color: Colors.foreground
                            font.family: Typography.display
                            font.pixelSize: Typography.row
                            font.weight: Font.DemiBold
                        }

                        Slider {
                            id: slider
                            width: parent.width
                            height: 24
                            from: config.smallest
                            to: page.roomy ? page.current.empty : from
                            stepSize: 500e6
                            value: config.size
                            onMoved: {
                                page.confirming = false;
                                config.size = value;
                                config.mode = "empty";
                            }

                            background: Rectangle {
                                x: slider.leftPadding
                                y: slider.topPadding + slider.availableHeight / 2 - height / 2
                                width: slider.availableWidth
                                height: 4
                                radius: 2
                                color: Colors.alpha(Colors.foreground, 0.12)

                                Rectangle {
                                    width: slider.visualPosition * parent.width
                                    height: parent.height
                                    radius: 2
                                    color: Colors.accent
                                }
                            }
                            handle: Rectangle {
                                x: slider.leftPadding + slider.visualPosition * (slider.availableWidth - width)
                                y: slider.topPadding + slider.availableHeight / 2 - height / 2
                                width: 18
                                height: 18
                                radius: 9
                                scale: slider.activeFocus ? 1.3 : 1
                                color: Colors.foreground
                            }
                        }

                        Note {
                            text: qsTr("Slide to pick how much of the %1 of empty space OSyx takes. Everything else on the disk stays.").arg(config.format(page.roomy ? page.current.empty : 0))
                        }
                    }
                }

                Note {
                    visible: page.roomy && !page.wiping && page.current.bitlocker
                    text: qsTr("Windows may ask for its BitLocker recovery key on the next start.")
                }

                Tile {
                    width: parent.width
                    height: 76
                    visible: page.taken && page.current.erasable
                    selected: page.wiping
                    rim: page.confirming || page.wiping ? Colors.danger : Colors.foreground
                    onClicked: {
                        if (page.wiping) {
                            config.mode = page.roomy ? "empty" : "";
                        } else if (page.confirming) {
                            config.mode = "erase";
                            page.confirming = false;
                        } else {
                            page.confirming = true;
                        }
                    }

                    Column {
                        anchors.fill: parent
                        anchors.margins: Spacing.inset
                        spacing: Spacing.gap

                        Text {
                            text: page.wiping ? qsTr("OSyx gets the whole disk") : page.confirming ? qsTr("Confirm?") : qsTr("Erase the whole disk")
                            color: page.confirming || page.wiping ? Colors.danger : Colors.foreground
                            font.family: Typography.display
                            font.pixelSize: Typography.row
                            font.weight: Font.DemiBold
                        }
                        Note {
                            text: page.wiping ? qsTr("Nothing is erased until you press Install. Click to undo.") : page.systems ? qsTr("Everything on it gets deleted, %1 too.").arg(page.systems) : qsTr("Everything on it gets deleted.")
                        }
                    }
                }
            }
        }
        Column {
            id: lock
            width: Math.min(parent.width, Spacing.contentWidth)
            spacing: Spacing.gap
            visible: page.locking

            Note {
                text: qsTr("OSyx encrypts your disk. No one can read your files, even if they put the disk in another computer.")
            }
            Note {
                text: qsTr("You won't need this key day to day. Your computer has a security chip, the Trusted Platform Module, and it opens the disk for you at every start.")
            }
            Note {
                text: qsTr("If something changes, like a new motherboard, the chip stops and your computer asks for this key. Type it with the dashes.")
            }

            Glass {
                width: parent.width
                height: page.scanning ? Spacing.qr + 2 * Spacing.inset : Spacing.keyHeight

                Behavior on height {
                    NumberAnimation {
                        duration: Motion.transition
                        easing.type: Easing.OutCubic
                    }
                }

                Text {
                    anchors.fill: parent
                    anchors.margins: Spacing.inset
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                    fontSizeMode: Text.HorizontalFit
                    text: config.key
                    color: Colors.foreground
                    font.family: Typography.mono
                    font.pixelSize: Sizes.key
                    opacity: page.scanning ? 0 : 1

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Motion.transition
                        }
                    }
                }

                Image {
                    anchors.centerIn: parent
                    width: Spacing.qr
                    height: Spacing.qr
                    source: config.qr
                    smooth: false
                    opacity: page.scanning ? 1 : 0

                    Behavior on opacity {
                        NumberAnimation {
                            duration: Motion.transition
                        }
                    }
                }
            }

            Note {
                horizontalAlignment: Text.AlignHCenter
                text: page.scanning ? qsTr("Press C to see the key again") : qsTr("Press C for a QR code")
            }
            Note {
                warning: true
                text: qsTr("This is the only time you'll see it. If your computer asks for it and you don't have it, your files are gone. No one can get them back.")
            }
            Note {
                text: qsTr("After the install you'll see a blue screen, just once, because OSyx is new on this computer. It's super simple, and the last page shows you how to do it.")
            }
        }
    }
}

import QtQuick
import QtQuick.Window
import design

Image {
    required property real cardWidth

    visible: false
    asynchronous: true
    cache: false
    fillMode: Image.PreserveAspectFit
    sourceSize.width: Math.ceil(cardWidth * Effects.marbleWidth * Screen.devicePixelRatio)
}

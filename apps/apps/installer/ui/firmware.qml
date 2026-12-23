import osyx.firmware 1.0
import design

Action {
    text: qsTr("Restart to settings")
    primary: true
    onClicked: Firmware.restart()
}

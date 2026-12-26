import QtQuick
import io.calamares.ui 1.0
import "design/primitives"

Page {
    id: page

    readonly property string english: "en_US.UTF-8"
    property bool found: false

    footerVisible: false

    function onActivate() {
        config.currentLanguageCode = english;
        config.currentLCCode = english;
        if (found)
            Qt.callLater(leave);
        else
            look();
    }

    function look() {
        const request = new XMLHttpRequest();
        request.onreadystatechange = () => {
            if (request.readyState !== XMLHttpRequest.DONE || !patience.running)
                return;
            if (request.status === 200)
                place(request.responseText);
            leave();
        };
        patience.restart();
        request.open("GET", "https://geoip.kde.org/v1/calamares");
        request.send();
    }

    function place(answer: string) {
        const match = answer.match(/"time_zone"\s*:\s*"([A-Za-z_]+)\/([A-Za-z0-9_\/+-]+)"/);
        if (!match)
            return;
        config.setCurrentLocation(match[1], match[2]);
        found = config.currentTimezoneCode === match[1] + "/" + match[2];
        // calamares answers an unknown zone with new york
        if (!found)
            config.setCurrentLocation("Atlantic", "Reykjavik");
    }

    function leave() {
        patience.stop();
        if (ViewManager.currentStepIndex === 2)
            ViewManager.next();
    }

    Timer {
        id: patience
        interval: 4000
        onTriggered: page.leave()
    }
}

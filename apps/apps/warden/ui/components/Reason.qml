import QtQuick
import design

Label {
    id: root

    required property string full
    readonly property real wanted: Math.ceil(Math.max(...full.split("\n").map(line => metrics.advanceWidth(line))))

    function _cut(kept: int): string {
        return full.slice(0, Math.ceil(kept / 2)) + " ... " + full.slice(full.length - Math.floor(kept / 2));
    }

    function _fit(): void {
        text = full;
        if (!truncated)
            return;
        let fits = 0;
        let spills = full.length;
        while (spills - fits > 1) {
            const kept = Math.floor((fits + spills) / 2);
            text = _cut(kept);
            if (truncated)
                spills = kept;
            else
                fits = kept;
        }
        text = _cut(fits);
    }

    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    maximumLineCount: 4
    elide: Text.ElideRight
    font.pixelSize: Typography.note

    onFullChanged: _fit()
    onWidthChanged: _fit()
    Component.onCompleted: _fit()

    FontMetrics {
        id: metrics
        font: root.font
    }
}

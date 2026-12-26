import QtQuick
import design
import "../tokens"

Canvas {
    id: root

    readonly property var theme: Colors.palette

    onThemeChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()

    onPaint: {
        if (width < 2 || height < 2)
            return;
        const ctx = getContext("2d");
        ctx.clearRect(0, 0, width, height);
        const vignette = ctx.createRadialGradient(width / 2, height / 2, 0, width / 2, height / 2, Math.hypot(width, height) * Backdrop.vignetteRadius);
        vignette.addColorStop(0, Colors.alpha(Colors.background, 0));
        vignette.addColorStop(Backdrop.vignetteMidpoint, Colors.alpha(Colors.background, Backdrop.vignetteMiddleOpacity));
        vignette.addColorStop(1, Colors.alpha(Colors.background, Backdrop.vignetteEdgeOpacity));
        ctx.fillStyle = vignette;
        ctx.fillRect(0, 0, width, height);
        ctx.fillStyle = Colors.alpha(Colors.background, Backdrop.vignetteBaseOpacity);
        ctx.fillRect(0, 0, width, height);
    }
}

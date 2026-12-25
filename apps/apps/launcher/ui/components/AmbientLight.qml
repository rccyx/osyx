import QtQuick
import "../tokens"

Surface {
    id: root

    onPaint: {
        if (width < 2 || height < 2)
            return;
        const ctx = getContext("2d");
        ctx.clearRect(0, 0, width, height);
        const vignette = ctx.createRadialGradient(width / 2, height / 2, 0, width / 2, height / 2, Math.hypot(width, height) * Effects.vignetteRadius);
        vignette.addColorStop(0, Style.alpha(colors.background, 0));
        vignette.addColorStop(Effects.vignetteMidpoint, Style.alpha(colors.background, Effects.vignetteMiddleOpacity));
        vignette.addColorStop(1, Style.alpha(colors.background, Effects.vignetteEdgeOpacity));
        ctx.fillStyle = vignette;
        ctx.fillRect(0, 0, width, height);
        ctx.fillStyle = Style.alpha(colors.background, Effects.vignetteBaseOpacity);
        ctx.fillRect(0, 0, width, height);
    }
}

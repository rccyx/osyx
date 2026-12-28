import QtQuick
import design

Canvas {
    id: root

    property real cornerRadius: Metrics.radius
    property real lightX: Effects.pointerX
    property real lightY: Effects.pointerY
    property real interaction: 0
    property bool selected: false
    property bool bright: false
    property color rim: Colors.foreground
    readonly property var theme: Colors.palette

    readonly property real edgeTop: bright ? (selected ? Effects.brightRimTopSelected : Effects.brightRimTop) : (selected ? Effects.rimTopSelected : Effects.rimTop)
    readonly property real edgeMiddle: bright ? (selected ? Effects.brightRimMiddleSelected : Effects.brightRimMiddle) : (selected ? Effects.rimMiddleSelected : Effects.rimMiddle)
    readonly property real edgeBottom: bright ? (selected ? Effects.brightRimBottomSelected : Effects.brightRimBottom) : (selected ? Effects.rimBottomSelected : Effects.rimBottom)

    antialiasing: true
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onCornerRadiusChanged: requestPaint()
    onLightXChanged: requestPaint()
    onLightYChanged: requestPaint()
    onInteractionChanged: requestPaint()
    onSelectedChanged: requestPaint()
    onRimChanged: requestPaint()
    onBrightChanged: requestPaint()
    onThemeChanged: requestPaint()

    function outline(ctx: var, inset: real): void {
        const x = inset;
        const y = inset;
        const w = width - 2 * inset;
        const h = height - 2 * inset;
        const r = Math.max(0, Math.min(cornerRadius - inset, w / 2, h / 2));
        ctx.beginPath();
        ctx.moveTo(x + r, y);
        ctx.lineTo(x + w - r, y);
        ctx.quadraticCurveTo(x + w, y, x + w, y + r);
        ctx.lineTo(x + w, y + h - r);
        ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
        ctx.lineTo(x + r, y + h);
        ctx.quadraticCurveTo(x, y + h, x, y + h - r);
        ctx.lineTo(x, y + r);
        ctx.quadraticCurveTo(x, y, x + r, y);
        ctx.closePath();
    }

    onPaint: {
        if (width < 2 || height < 2)
            return;
        const ctx = getContext("2d");
        ctx.clearRect(0, 0, width, height);
        ctx.save();
        outline(ctx, 0.5);
        ctx.clip();

        const body = ctx.createLinearGradient(0, 0, width * Effects.glassSlope, height);
        body.addColorStop(0, Colors.alpha(Colors.mix(Colors.surface, Colors.foreground, Effects.glassTopMix), Effects.glassTopOpacity));
        body.addColorStop(Effects.glassMidpoint, Colors.alpha(Colors.mix(Colors.surface, Colors.foreground, Effects.glassMiddleMix), Effects.glassMiddleOpacity));
        body.addColorStop(1, Colors.alpha(Colors.mix(Colors.surface, Colors.background, Effects.glassBottomMix), Effects.glassBottomOpacity));
        ctx.fillStyle = body;
        ctx.fillRect(0, 0, width, height);

        const sheen = ctx.createRadialGradient(width * Effects.sheenX, 0, 0, width * Effects.sheenX, 0, Math.max(width, height) * Effects.sheenRadius);
        sheen.addColorStop(0, Colors.alpha(Colors.foreground, Effects.sheenOpacity));
        sheen.addColorStop(1, Colors.alpha(Colors.foreground, 0));
        ctx.fillStyle = sheen;
        ctx.fillRect(0, 0, width, height);

        if (interaction > 0.001) {
            if (bright) {
                outline(ctx, Effects.brightGlowInset);
                ctx.clip();
            }
            const px = width * lightX;
            const py = height * lightY;
            const glow = ctx.createRadialGradient(px, py, 0, px, py, Math.max(width, height) * Effects.glowRadius);
            glow.addColorStop(0, Colors.alpha(Colors.mix(Colors.foreground, Colors.accent, Effects.glowMix), Effects.glowOpacity * interaction));
            glow.addColorStop(Effects.glowMidpoint, Colors.alpha(Colors.accent, Effects.glowMiddleOpacity * interaction));
            glow.addColorStop(1, Colors.alpha(Colors.accent, 0));
            ctx.fillStyle = glow;
            ctx.fillRect(0, 0, width, height);
        }
        ctx.restore();

        outline(ctx, 0.75);
        const edge = ctx.createLinearGradient(0, 0, width, height);
        edge.addColorStop(0, Colors.alpha(rim, edgeTop));
        edge.addColorStop(Effects.rimMidpoint, Colors.alpha(Colors.border, edgeMiddle));
        edge.addColorStop(1, Colors.alpha(rim, edgeBottom));
        ctx.strokeStyle = edge;
        ctx.lineWidth = bright ? Effects.brightRimStroke : Effects.rimStroke;
        ctx.stroke();
    }
}

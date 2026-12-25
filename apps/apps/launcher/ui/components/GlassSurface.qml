import QtQuick
import "../tokens"

Surface {
    id: root
    required property real cornerRadius
    property real lightX: Effects.pointerX
    property real lightY: Effects.pointerY
    property real interaction: 0
    property bool selected: false

    antialiasing: true
    onCornerRadiusChanged: requestPaint()
    onLightXChanged: requestPaint()
    onLightYChanged: requestPaint()
    onInteractionChanged: requestPaint()
    onSelectedChanged: requestPaint()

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
        body.addColorStop(0, Style.alpha(Style.mix(colors.surface, colors.foreground, Effects.glassTopMix), Effects.glassTopOpacity));
        body.addColorStop(Effects.glassMidpoint, Style.alpha(Style.mix(colors.surface, colors.foreground, Effects.glassMiddleMix), Effects.glassMiddleOpacity));
        body.addColorStop(1, Style.alpha(Style.mix(colors.surface, colors.background, Effects.glassBottomMix), Effects.glassBottomOpacity));
        ctx.fillStyle = body;
        ctx.fillRect(0, 0, width, height);

        const sheen = ctx.createRadialGradient(width * Effects.sheenX, 0, 0, width * Effects.sheenX, 0, Math.max(width, height) * Effects.sheenRadius);
        sheen.addColorStop(0, Style.alpha(colors.foreground, Effects.sheenOpacity));
        sheen.addColorStop(1, Style.alpha(colors.foreground, 0));
        ctx.fillStyle = sheen;
        ctx.fillRect(0, 0, width, height);

        if (interaction > 0.001) {
            ctx.save();
            outline(ctx, 2);
            ctx.clip();
            const px = width * lightX;
            const py = height * lightY;
            const glow = ctx.createRadialGradient(px, py, 0, px, py, Math.max(width, height) * Effects.glowRadius);
            glow.addColorStop(0, Style.alpha(Style.mix(colors.foreground, colors.accent, Effects.glowMix), Effects.glowOpacity * interaction));
            glow.addColorStop(Effects.glowMidpoint, Style.alpha(colors.accent, Effects.glowMiddleOpacity * interaction));
            glow.addColorStop(1, Style.alpha(colors.accent, 0));
            ctx.fillStyle = glow;
            ctx.fillRect(0, 0, width, height);
            ctx.restore();
        }
        ctx.restore();

        outline(ctx, 0.75);
        const rim = ctx.createLinearGradient(0, 0, width, height);
        rim.addColorStop(0, Style.alpha(colors.foreground, selected ? Effects.rimTopSelected : Effects.rimTop));
        rim.addColorStop(Effects.rimMidpoint, Style.alpha(colors.border, selected ? Effects.rimMiddleSelected : Effects.rimMiddle));
        rim.addColorStop(1, Style.alpha(colors.foreground, selected ? Effects.rimBottomSelected : Effects.rimBottom));
        ctx.strokeStyle = rim;
        ctx.lineWidth = Effects.rimStroke;
        ctx.stroke();
    }
}

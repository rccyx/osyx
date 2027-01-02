#version 440
#extension GL_GOOGLE_include_directive : require
#include "../generated/effects.glsl"

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
  mat4 qt_Matrix;
  float qt_Opacity;
  float cornerRadius;
  float spread;
  float unit;
  float pictured;
  float pictureShape;
  float interaction;
  float lift;
  float running;
  float turn;
  float alarm;
  vec2 plane;
  vec2 light;
  vec4 background;
  vec4 foreground;
  vec4 accent;
  vec4 border;
  vec4 rim;
};
layout(binding = 1) uniform sampler2D picture;

const float FULL_TURN = 6.2831853;

float distance_to_edge(vec2 point) {
  float radius = min(cornerRadius, min(plane.x, plane.y) / 2.0);
  vec2 corner = abs(point - plane / 2.0) - plane / 2.0 + radius;
  return length(max(corner, 0.0)) + min(max(corner.x, corner.y), 0.0) - radius;
}

vec4 clear(vec3 color, float opacity) {
  return vec4(color * opacity, opacity);
}

vec4 over(vec4 top, vec4 below) {
  return top + below * (1.0 - top.a);
}

vec4 between(vec4 from, vec4 to, vec2 range, float at) {
  return mix(from, to, clamp((at - range.x) / (range.y - range.x), 0.0, 1.0));
}

float solid(float across) {
  if (across < 0.5)
    return mix(1.0, MARBLE_MIDDLE, across / 0.5);
  if (across < 0.78)
    return mix(MARBLE_MIDDLE, MARBLE_NEAR, (across - 0.5) / 0.28);
  return mix(MARBLE_NEAR, MARBLE_EDGE, clamp((across - 0.78) / 0.22, 0.0, 1.0));
}

vec4 stone(vec2 point) {
  float width = MARBLE_WIDTH * plane.x;
  vec2 at = vec2(1.0 - (plane.x - point.x) / width,
                 0.5 + (point.y - plane.y / 2.0) / (width * pictureShape));
  vec3 veins = texture(picture, clamp(at, 0.0, 1.0)).rgb;
  float cover = mix(1.0, solid(point.x / plane.x), pictured);
  return vec4(mix(veins, background.rgb, cover), 1.0);
}

vec4 glow(vec2 point) {
  float away = length(point - light) / (26.0 * unit);
  vec4 center = clear(mix(foreground.rgb, accent.rgb, GLOW_MIX), MARBLE_GLOW);
  vec4 middle = clear(accent.rgb, MARBLE_GLOW_MIDDLE);
  vec4 color = away < 0.35 ? between(center, middle, vec2(0.0, 0.35), away)
                           : between(middle, vec4(0.0), vec2(0.35, 1.0), away);
  return color * interaction;
}

vec4 stroke(vec2 point) {
  float at = dot(point, plane) / dot(plane, plane);
  vec4 middle = clear(border.rgb, 0.38);
  return at < 0.45
             ? between(clear(rim.rgb, 0.46), middle, vec2(0.0, 0.45), at)
             : between(middle, clear(rim.rgb, 0.18), vec2(0.45, 1.0), at);
}

vec4 runner(vec2 point) {
  vec2 from = point - plane / 2.0;
  float at = fract(atan(from.x, -from.y) / FULL_TURN - turn);
  vec4 body = clear(accent.rgb, 1.0);
  vec4 head = clear(foreground.rgb, 1.0);
  if (at < 0.80)
    return between(vec4(0.0), body, vec2(0.58, 0.80), at);
  if (at < 0.84)
    return between(body, head, vec2(0.80, 0.84), at);
  return between(head, vec4(0.0), vec2(0.84, 0.93), at);
}

float soft(float outside, float blur) {
  return 1.0 - smoothstep(-blur, blur, outside);
}

vec4 around(vec2 point, float outside) {
  float under = distance_to_edge(point - vec2(0.0, 1.2 * unit));
  vec4 color = vec4(0.0, 0.0, 0.0, MARBLE_SHADOW * soft(under, 3.4 * unit)) * lift;
  color = over(clear(accent.rgb, MARBLE_HALO * soft(outside, 2.6 * unit)) * lift, color);
  return over(clear(rim.rgb, MARBLE_ALARM * soft(outside - 0.2 * unit, 3.0 * unit)) * alarm,
              color);
}

void main() {
  vec2 point = qt_TexCoord0 * (plane + 2.0 * spread) - spread;
  float outside = distance_to_edge(point);
  float density = 1.0 / max(length(vec2(dFdx(outside), dFdy(outside))), 0.0001);
  float inside = clamp(0.5 - outside * density, 0.0, 1.0);

  vec4 color = over(glow(point), stone(point));
  color = over(clear(rim.rgb, MARBLE_ALARM_INSIDE * soft(-outside, 2.4 * unit)) * alarm, color);
  float pixel = max(unit / 10.0, 1.0 / density);
  float line = clamp((outside + pixel) * density + 0.5, 0.0, 1.0);
  color = over(stroke(point) * line, color);
  float bright = clamp((outside + 1.6 * pixel) * density + 0.5, 0.0, 1.0);
  color = over(runner(point) * bright * running, color);

  fragColor = (color * inside + around(point, outside) * (1.0 - inside)) * qt_Opacity;
}

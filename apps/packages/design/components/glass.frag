#version 440
#extension GL_GOOGLE_include_directive : require
#include "../generated/effects.glsl"

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
  mat4 qt_Matrix;
  float qt_Opacity;
  float cornerRadius;
  float interaction;
  vec2 plane;
  vec2 light;
  vec3 edge;
  vec4 background;
  vec4 surface;
  vec4 foreground;
  vec4 accent;
  vec4 border;
  vec4 rim;
};

float distance_to_edge(vec2 point) {
  float radius = min(cornerRadius, min(plane.x, plane.y) / 2.0);
  vec2 corner = abs(point - plane / 2.0) - plane / 2.0 + radius;
  return length(max(corner, 0.0)) + min(max(corner.x, corner.y), 0.0) - radius;
}

vec4 fade(vec4 from, vec4 to, float amount) {
  vec4 color = mix(from, to, clamp(amount, 0.0, 1.0));
  return vec4(color.rgb * color.a, color.a);
}

vec4 three_stops(vec4 first, vec4 second, vec4 third, float middle, float at) {
  return at < middle ? fade(first, second, at / middle)
                     : fade(second, third, (at - middle) / (1.0 - middle));
}

vec4 over(vec4 top, vec4 below) {
  return top + below * (1.0 - top.a);
}

float along(vec2 point, vec2 direction) {
  return dot(point, direction) / dot(direction, direction);
}

vec4 body(vec2 point) {
  vec4 top = vec4(mix(surface.rgb, foreground.rgb, GLASS_TOP_MIX), GLASS_TOP_OPACITY);
  vec4 middle =
      vec4(mix(surface.rgb, foreground.rgb, GLASS_MIDDLE_MIX), GLASS_MIDDLE_OPACITY);
  vec4 bottom =
      vec4(mix(surface.rgb, background.rgb, GLASS_BOTTOM_MIX), GLASS_BOTTOM_OPACITY);
  float at = along(point, vec2(plane.x * GLASS_SLOPE, plane.y));
  return three_stops(top, middle, bottom, GLASS_MIDPOINT, at);
}

vec4 sheen(vec2 point, float side) {
  float away = length(point - vec2(plane.x * SHEEN_X, 0.0)) / (side * SHEEN_RADIUS);
  return fade(vec4(foreground.rgb, SHEEN_OPACITY), vec4(foreground.rgb, 0.0), away);
}

vec4 glow(vec2 point, float side) {
  vec4 center = vec4(mix(foreground.rgb, accent.rgb, GLOW_MIX), GLOW_OPACITY);
  vec4 middle = vec4(accent.rgb, GLOW_MIDDLE_OPACITY);
  float away = length(point - light * plane) / (side * GLOW_RADIUS);
  return three_stops(center, middle, vec4(accent.rgb, 0.0), GLOW_MIDPOINT, away) *
         interaction;
}

vec4 stroke(vec2 point) {
  return three_stops(vec4(rim.rgb, edge.x), vec4(border.rgb, edge.y),
                     vec4(rim.rgb, edge.z), RIM_MIDPOINT, along(point, plane));
}

void main() {
  vec2 point = qt_TexCoord0 * plane;
  float side = max(plane.x, plane.y);
  float outside = distance_to_edge(point);
  float density = 1.0 / max(length(vec2(dFdx(outside), dFdy(outside))), 0.0001);

  vec4 color = over(sheen(point, side), body(point));
  float lit = clamp(0.5 - (outside + GLOW_INSET) * density, 0.0, 1.0);
  color = over(glow(point, side) * lit, color);
  color *= clamp(0.5 - (outside + 0.5) * density, 0.0, 1.0);

  float line = RIM_STROKE / 2.0 - abs(outside + 0.75);
  color = over(stroke(point) * clamp(line * density + 0.5, 0.0, 1.0), color);
  fragColor = color * qt_Opacity;
}

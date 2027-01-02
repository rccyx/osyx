#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
  mat4 qt_Matrix;
  float qt_Opacity;
  float start;
  float end;
  float rest;
  float extent;
};
layout(binding = 1) uniform sampler2D source;

void main() {
  float at = qt_TexCoord0.y * extent;
  float top = clamp(at / max(start, 1.0), 0.0, 1.0);
  float bottom = clamp((extent - at - rest) / max(end - rest, 1.0), 0.0, 1.0);
  fragColor = texture(source, qt_TexCoord0) * min(top, bottom) * qt_Opacity;
}

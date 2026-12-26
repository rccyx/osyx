#version 330 core
uniform sampler2D source;
uniform int count;
uniform float side;
out vec4 color;

void main()
{
  vec2 p = (gl_FragCoord.xy / side * 2.0 - 1.0) * 1.2;
  float nearest = 9.0;
  bool inside = false;
  for (int i = 0; i < count; ++i) {
    vec4 s = texelFetch(source, ivec2(i % 64, i / 64), 0);
    vec2 e = s.zw - s.xy;
    vec2 w = p - s.xy;
    vec2 d = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    nearest = min(nearest, dot(d, d));
    if ((s.y <= p.y) != (s.w <= p.y) && w.x < w.y * e.x / e.y) {
      inside = !inside;
    }
  }
  color = vec4(sqrt(nearest) * (inside ? -1.0 : 1.0));
}

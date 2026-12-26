#version 330 core
uniform sampler2D source;
out vec4 color;

const float SPREAD = 7.2;
const float SPAN = 2.4;

void main()
{
  ivec2 at = ivec2(gl_FragCoord.xy);
  ivec2 last = textureSize(source, 0) - 1;
  vec3 sum = vec3(0.0);
  float total = 0.0;
  for (int y = -6; y <= 6; ++y) {
    for (int x = -6; x <= 6; ++x) {
      float weight = exp(-float(x * x + y * y) / SPREAD);
      float d = texelFetch(source, clamp(at + ivec2(x, y), ivec2(0), last), 0).r;
      sum += weight * d * vec3(1.0, x, y);
      total += weight;
    }
  }
  sum /= total;
  color = vec4(sum.x, sum.yz * 2.0 / SPREAD * float(last.x + 1) / SPAN, 0.0);
}

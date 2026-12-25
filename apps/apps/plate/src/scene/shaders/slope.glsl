#version 330 core
uniform sampler2D source;
uniform float side;
out vec4 color;

const float REACH = 0.004;
const float SPAN = 2.4;

void main()
{
  vec2 at = gl_FragCoord.xy / side;
  vec2 across = vec2(REACH, 0.0);
  float x = texture(source, at + across).r - texture(source, at - across).r;
  float y = texture(source, at + across.yx).r - texture(source, at - across.yx).r;
  color = vec4(vec2(x, y) / (2.0 * SPAN * REACH), texture(source, at).gb);
}

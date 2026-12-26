uniform bool asks_finish, asks_paint;
uniform float side;
out vec4 color;

void main()
{
  if (asks_finish) {
    color = vec4(FINISH.rough, FINISH.sheen, FINISH.diffuse, 0.0);
    return;
  }
  vec2 p = (gl_FragCoord.xy / side * 2.0 - 1.0) * 1.2 + 5.0;
  color = vec4(surface(p) * vec3(FINISH.relief, FINISH.gloss, 1.0), 0.0);
  if (asks_paint) {
    float cover = clamp(paint.a, 0.0, 1.0);
    color = vec4(pow(clamp(paint.rgb, 0.0, 1.0), vec3(2.2)) * cover, cover);
  }
}

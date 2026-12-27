const Finish FINISH = Finish(0.050, 0.06, 1.10, 0.0, 0.14);

vec3 surface(vec2 p)
{
  vec2 q = stir(p * 1.4, 0.9);
  vec2 near = cells(q * 2.6);
  float edge = near.y - near.x;
  float dome = sqrt(smoothstep(0.0, 0.55, edge));
  float flow = 0.5 + 0.5 * sin(dot(q, vec2(0.6, 0.8)) * 5.0 + 4.0 * clouds(q));
  float bubbles = smoothstep(0.30, 0.55, clouds(p * 1.5 + 4.0));
  float h = mix(flow, dome, bubbles);
  return vec3(h, 1.0, mix(0.55, 1.0, mix(1.0, dome, bubbles)));
}

const Finish FINISH = Finish(0.030, 1.0, 0.12, 0.10, 0.60);

vec3 surface(vec2 p)
{
  vec2 q = stir(p * 2.0, 1.1);
  vec2 near = cells(q * 1.7);
  float edge = near.y - near.x;
  float crack = 1.0 - smoothstep(0.0, 0.07, edge);
  float lip = smoothstep(0.02, 0.07, edge) * (1.0 - smoothstep(0.07, 0.17, edge));
  float rock = 0.65 * clouds(p * 7.0) + 0.12 * noise(p * 60.0);
  return vec3(rock * (1.0 - crack) - 0.35 * crack, 0.55 + 3.2 * lip,
              mix(0.75 + 0.35 * rock, 0.12, crack));
}

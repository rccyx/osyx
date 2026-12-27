const Finish FINISH = Finish(0.010, 0.05, 1.0, 0.0, 0.20);

vec3 surface(vec2 p)
{
  vec2 q = stir(p * 1.3, 1.5);
  float v = dot(q, vec2(0.86, 0.50)) * 6.0 + 4.0 * clouds(q * 0.8);
  float layer = floor(v);
  float band = fract(v);
  float groove = smoothstep(0.0, 0.14, min(band, 1.0 - band));
  float lines = 0.5 + 0.5 * sin(v * 25.0);
  float tone = hash(vec2(layer, 7.0));
  return vec3(groove * (0.55 + 0.35 * hash(vec2(layer, 2.0))) + 0.05 * lines,
              mix(0.60, 1.15, tone), mix(0.45, 1.0, groove) * mix(0.75, 1.10, tone));
}

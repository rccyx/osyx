const Finish FINISH = Finish(0.10, 1.0, 0.12, 0.25, 0.64);

vec3 surface(vec2 p)
{
  vec2 drift = vec2(noise(p * 0.9 + 3.0), noise(p * 0.9 + 21.0)) - 0.5;
  vec2 q = p - 5.0 + 0.9 * drift;
  float turn = 1.5 * exp(-1.1 * dot(q, q));
  q = mat2(cos(turn), sin(turn), -sin(turn), cos(turn)) * q;
  float v = dot(q, vec2(0.55, 0.83)) * 8.0 + 1.6 * noise(p * 1.1 + 40.0);
  float h = 0.5 + 0.5 * sin(v);
  return vec3(h, 1.0, mix(0.72, 1.04, h));
}

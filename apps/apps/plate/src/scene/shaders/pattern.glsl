#version 330 core
struct Finish {
  float relief, rough, gloss, sheen, diffuse;
};

vec4 paint = vec4(0.0);

float hash(vec2 p)
{
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

float noise(vec2 p)
{
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
             mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float clouds(vec2 p)
{
  float sum = 0.0;
  float weight = 0.5;
  for (int i = 0; i < 5; ++i) {
    sum += weight * noise(p);
    p = mat2(1.6, 1.2, -1.2, 1.6) * p + 11.7;
    weight *= 0.5;
  }
  return sum;
}

vec2 stir(vec2 p, float amount)
{
  return p + amount * (vec2(clouds(p + 3.1), clouds(p + vec2(9.2, 5.7))) - 0.5);
}

vec2 cells(vec2 p)
{
  vec2 i = floor(p);
  float first = 9.0;
  float second = 9.0;
  for (int y = -1; y <= 1; ++y) {
    for (int x = -1; x <= 1; ++x) {
      vec2 at = i + vec2(x, y);
      vec2 d = at + vec2(hash(at), hash(at + 17.3)) - p;
      float far = length(d);
      second = min(second, max(first, far));
      first = min(first, far);
    }
  }
  return vec2(first, second);
}

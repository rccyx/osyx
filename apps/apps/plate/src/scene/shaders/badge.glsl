#version 330 core
struct Coat {
  vec3 shade, body, accent;
  float rough, sheen, diffuse;
};

struct Hit {
  vec3 at;
  bool solid, edge;
};

uniform sampler2D outline;
uniform sampler2D surface_before, surface_now;
uniform sampler2D paint_before, paint_now;
uniform Coat before, now;
uniform mat3 world;
uniform vec2 center;
uniform float unit, lift, sweep, shown, mirror, melt;
out vec4 color;

const float DEPTH = 0.15;
const float ROUND = 0.035;
const float FLOOR = -1.02;
const float SPAN = 2.4;
const float DOME = 0.11;
const vec2 SQUASH = vec2(0.64, 1.0);
const vec2 SHEAR = vec2(0.45, 0.60);
const vec3 BOX = vec3(1.0, 1.0, 0.24);
const vec3 EYE = vec3(0.0, 0.35, 6.2);
const vec3 LAMP = vec3(-0.3041, 0.6516, 0.6950);
const vec3 LEFT_RIM = vec3(-0.9525, 0.1203, -0.2807);
const vec3 RIGHT_RIM = vec3(0.9111, 0.2398, -0.3357);
const float FILL = 0.06;
const vec3 LUMA = vec3(0.21, 0.72, 0.07);

vec3 traced(vec2 p)
{
  vec2 q = clamp(p, -1.19, 1.19);
  vec3 field = textureLod(outline, q / SPAN + 0.5, 0.0).rgb;
  field.r += length(p - q);
  return field;
}

vec2 walls(vec3 p, float edge)
{
  float face = DEPTH + 0.07 - DOME * dot(p.xy * SQUASH, p.xy);
  return vec2(edge, abs(p.z) - face) + ROUND;
}

float badge(vec3 p)
{
  vec2 q = walls(p, traced(p.xy).r);
  return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - ROUND;
}

vec3 normal(vec3 p)
{
  vec3 field = traced(p.xy);
  vec2 q = walls(p, field.r);
  vec2 pull = max(q.x, q.y) > 0.0 ? max(q, 0.0) : vec2(q.x > q.y, q.x <= q.y);
  vec2 slope = pull.x * field.gb + pull.y * 2.0 * DOME * SQUASH * p.xy;
  return normalize(vec3(slope, pull.y * sign(p.z)));
}

Hit march(vec3 origin, vec3 ray)
{
  vec3 a = (-BOX - origin) / ray;
  vec3 b = (BOX - origin) / ray;
  vec3 low = min(a, b);
  vec3 high = max(a, b);
  float t = max(max(low.x, low.y), max(low.z, 0.0));
  float end = min(high.x, min(high.y, high.z));
  float last = 9.0;
  float closest = 9.0;
  for (int i = 0; i < 72 && t < end; ++i) {
    vec3 p = origin + ray * t;
    float d = badge(p);
    if (d < 0.0012) {
      return Hit(p, true, closest * unit < 0.75);
    }
    if (d > last) {
      closest = min(closest, last);
    }
    last = d;
    t += d * 0.85;
  }
  return Hit(origin, false, min(closest, last) * unit < 0.75);
}

float bar(float x, float width, float soft)
{
  return smoothstep(-width - soft, -width + soft, x) *
         (1.0 - smoothstep(width - soft, width + soft, x));
}

float studio(vec3 p, vec3 r, float rough)
{
  float light = 0.018 * (0.6 + 0.4 * r.y);
  if (r.z > 0.02) {
    vec2 h = p.xy + r.xy * ((4.2 - p.z) / r.z);
    float u = h.x * 0.80 + h.y * 0.60 - sweep;
    float v = h.y * 0.80 - h.x * 0.60;
    light += 4.6 * bar(u, 0.20, 0.12 + 0.75 * rough) * mix(1.0, 0.45, rough) *
             bar(v, 6.0, 1.5);
    light += 0.42 * bar(u - 1.35, 0.70, 0.45 + 0.6 * rough) * bar(v, 6.0, 2.0);
    light += 0.16 * bar(u + 2.6, 1.1, 0.9);
  }
  if (r.y > 0.02) {
    vec2 h = p.xz + r.xz * ((3.4 - p.y) / r.y);
    light += 1.7 * bar(h.x, 2.4, 0.9) * bar(h.y - 0.3, 0.8, 0.5 + 0.6 * rough);
  }
  light += 1.5 * pow(max(dot(r, LEFT_RIM), 0.0), 18.0);
  return light + 1.1 * pow(max(dot(r, RIGHT_RIM), 0.0), 22.0);
}

vec2 unrolled(vec3 p)
{
  return (p.xy + p.z * SHEAR) / SPAN;
}

vec4 sampled(sampler2D surface, vec3 p, vec3 n, vec3 ray)
{
  float reach = 1.0 / (unit * min(dot(ray, n), -0.08));
  vec3 across = transpose(world)[0] / unit - ray * dot(transpose(world)[0], n) * reach;
  vec3 down = transpose(world)[1] / unit - ray * dot(transpose(world)[1], n) * reach;
  return textureGrad(surface, unrolled(p) + 0.5, unrolled(across), unrolled(down));
}

vec3 bumped(vec3 n, vec2 slope)
{
  vec3 lean = vec3(slope, dot(slope, SHEAR));
  return normalize(n - (lean - n * dot(lean, n)));
}

Coat painted(Coat coat, vec4 paint)
{
  float bare = 1.0 - paint.a;
  coat.shade = coat.shade * bare + paint.rgb;
  coat.body = coat.body * bare + paint.rgb;
  coat.accent = coat.accent * bare + mix(paint.rgb, vec3(paint.a), 0.3);
  return coat;
}

vec3 lit(Coat coat, vec4 surface, vec3 p, vec3 n, vec3 ray)
{
  vec3 wn = world * bumped(n, surface.xy);
  vec3 wr = world * ray;
  wn = normalize(wn - wr * max(dot(wn, wr) + 0.02, 0.0));
  float facing = -dot(wr, wn);
  float away = 1.0 - facing;
  float fresnel = 0.05 + 0.95 * pow(away, 5.0) * (1.0 - 0.8 * coat.rough);
  float diffuse = max(dot(wn, LAMP), 0.0);
  float light = studio(world * p, reflect(wr, wn), coat.rough) * surface.z;
  vec3 c = mix(coat.shade, coat.body, 0.42) *
           (coat.diffuse * diffuse + 0.05 * (0.5 + 0.5 * wn.y));
  c += light * (mix(coat.body, coat.accent, 0.55) * 0.42 + fresnel * 1.25);
  c += mix(coat.body, coat.accent, 0.35) * coat.sheen * 0.75 * pow(away, 2.2) *
       (0.35 + 0.65 * diffuse);
  c += mix(coat.shade, coat.body, 0.42) * FILL / (1.0 + 60.0 * dot(c, LUMA));
  return c * surface.w;
}

vec3 covered(vec3 p, vec3 n, vec3 ray)
{
  float open = mix(0.35, 1.0, clamp(badge(p + n * 0.12) / 0.12, 0.0, 1.0));
  vec3 fresh = lit(painted(now, sampled(paint_now, p, n, ray)),
                   sampled(surface_now, p, n, ray), p, n, ray);
  if (melt >= 1.0) {
    return fresh * open;
  }
  vec3 old = lit(painted(before, sampled(paint_before, p, n, ray)),
                 sampled(surface_before, p, n, ray), p, n, ray);
  return mix(old, fresh, melt) * open;
}

vec3 film(vec3 x)
{
  x *= 1.35;
  x = clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
  return pow(x, vec3(1.0 / 2.2));
}

vec4 look(vec2 at, out bool edge)
{
  mat3 local = transpose(world);
  vec3 ray = normalize(vec3(vec2(at.x - center.x, center.y - at.y) / unit, 0.0) - EYE);
  vec3 origin = EYE;
  float strength = 1.0;
  edge = false;
  for (int bounce = 0; bounce < 2; ++bounce) {
    vec3 r = local * ray;
    Hit hit = march(local * (origin - vec3(0.0, lift, 0.0)), r);
    edge = edge || hit.edge;
    if (hit.solid) {
      vec3 n = normal(hit.at);
      edge = edge || dot(n, r) > -0.2;
      float height = (world * hit.at).y + lift - FLOOR;
      strength *= bounce == 0 ? 1.0 : exp(-height * 2.2);
      return vec4(film(covered(hit.at, n, r)), 1.0) * strength;
    }
    if (ray.y >= 0.0 || mirror <= 0.0) {
      break;
    }
    origin += ray * ((FLOOR - origin.y) / ray.y);
    ray.y = -ray.y;
    strength = mirror;
  }
  return vec4(0.0);
}

void main()
{
  vec4 sum = vec4(0.0);
  int samples = 1;
  for (int i = 0; i < samples; ++i) {
    vec2 corner = i == 0 ? vec2(0.0) : vec2(i & 1, (i - 1) >> 1) * 0.5 - 0.25;
    bool edge;
    sum += look(gl_FragCoord.xy + corner, edge);
    samples = i == 0 && edge ? 5 : samples;
  }
  sum /= float(samples);
  vec3 straight = sum.a > 0.0 ? sum.rgb / sum.a : vec3(0.0);
  color = vec4(straight, sum.a * shown);
}

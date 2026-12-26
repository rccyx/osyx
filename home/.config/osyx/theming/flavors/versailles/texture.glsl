const Finish FINISH = Finish(0.006, 0.40, 0.38, 0.0, 1.00);

const vec3 SKY = vec3(0.20, 0.27, 0.32);
const vec3 CLOUD = vec3(0.80, 0.66, 0.48);
const vec3 CRIMSON = vec3(0.40, 0.12, 0.07);
const vec3 OCHRE = vec3(0.58, 0.36, 0.16);
const vec3 AZURE = vec3(0.10, 0.16, 0.25);
const vec3 UMBER = vec3(0.10, 0.060, 0.038);

vec2 turned(vec2 p, float angle)
{
  float c = cos(angle);
  float s = sin(angle);
  return vec2(c * p.x + s * p.y, c * p.y - s * p.x);
}

float bristles(vec2 p)
{
  float way = 5.0 * noise(p * 1.4 + 3.0);
  float wide = noise(turned(p, way) * vec2(13.0, 75.0));
  return 0.6 * wide + 0.4 * noise(turned(p, way + 0.3) * vec2(22.0, 150.0));
}

vec3 heaven(vec2 p)
{
  vec2 q = stir(p * 1.7, 1.3);
  float mass = clouds(q);
  float lit = clamp(0.5 + 4.0 * (mass - clouds(q + vec2(-0.10, 0.14))), 0.0, 1.0);
  vec3 cloud = mix(CLOUD * vec3(0.38, 0.34, 0.36), CLOUD, lit);
  vec3 air = SKY * (0.55 + 0.8 * noise(p * 1.3));
  return mix(air, cloud, smoothstep(0.40, 0.58, mass));
}

vec4 robe(vec2 p, vec3 dye, float seed, float lean)
{
  vec2 q = stir(p * 1.1 + seed, 0.9);
  float where = clouds(q * 0.9 + seed);
  float hang = turned(q, lean).x * 19.0 + 5.0 * noise(q * 2.2);
  float fold = 0.5 + 0.5 * sin(hang + 1.3 * sin(0.5 * hang));
  vec3 cloth = mix(UMBER, dye, smoothstep(-0.25, 0.80, fold));
  cloth = mix(cloth, dye * 1.25 + vec3(0.16, 0.11, 0.06), pow(fold, 4.0) * 0.60);
  return vec4(cloth, smoothstep(0.47, 0.60, where));
}

vec3 painting(vec2 p)
{
  vec3 color = heaven(p);
  vec4 red = robe(p, CRIMSON, 4.0, 0.5);
  vec4 gold = robe(p, OCHRE, 23.0, -0.6);
  vec4 blue = robe(p, AZURE, 41.0, 1.1);
  color = mix(color, blue.rgb, blue.a);
  color = mix(color, gold.rgb, gold.a);
  color = mix(color, red.rgb, red.a);
  float dusk = smoothstep(0.42, 0.72, clouds(p * 1.2 + 60.0));
  return mix(color, UMBER, 0.45 * dusk);
}

float crackle(vec2 p)
{
  vec2 c = cells(stir(p * 19.0, 0.6));
  float line = 1.0 - smoothstep(0.0, 0.045, c.y - c.x);
  return line * smoothstep(0.30, 0.55, clouds(p * 2.3 + 8.0));
}

vec3 surface(vec2 p)
{
  float brush = bristles(p);
  vec2 dab = p + 0.022 * (brush - 0.5);
  float crack = crackle(p);
  vec3 color = painting(dab + vec2(12.6, 9.4)) * (0.90 + 0.24 * brush);
  paint = vec4(color * (1.0 - 0.55 * crack), 1.0);
  return vec3(0.30 * brush - 0.30 * crack, 1.0 - 0.6 * crack, 1.0);
}

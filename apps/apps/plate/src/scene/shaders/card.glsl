#version 330 core
uniform sampler2D source;
uniform vec2 size, bars_at, bars_size, offset;
uniform vec3 body_color, accent_color;
uniform float shown, shine, unit;
uniform float levels[128];
uniform int count, rows;
out vec4 color;

const float SPACE = 0.42;
const float MOST_GAP = 24.0;
const float ROW_GAP = 8.0;

float rounded(vec2 p, vec2 low, vec2 high, float radius)
{
  vec2 q = abs(p - (low + high) * 0.5) - (high - low) * 0.5 + radius;
  float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - radius;
  return clamp(0.5 - d, 0.0, 1.0);
}

vec4 bars(vec2 p)
{
  int columns = (count + rows - 1) / rows;
  float gap = min(SPACE * bars_size.x / (float(columns) - SPACE), MOST_GAP * unit);
  float slot = (bars_size.x + gap) / float(columns);
  float step = (bars_size.y + ROW_GAP * unit) / float(rows);
  float tall = step - ROW_GAP * unit;
  int column = clamp(int((p.x + gap * 0.5) / slot), 0, columns - 1);
  int row = clamp(int(p.y / step), 0, rows - 1);
  int index = row * columns + column;
  if (index >= count) {
    return vec4(0.0);
  }
  vec2 low = vec2(float(column) * slot, float(row) * step);
  vec2 high = low + vec2(slot - gap, tall);
  float radius = min(min((high.x - low.x) * 0.5, tall * 0.12), 4.0 * unit);
  float height = mix(2.0 * radius, tall, clamp(levels[index], 0.0, 1.0));
  float fill = rounded(p, vec2(low.x, high.y - height), high, radius);
  float track = rounded(p, low, high, radius);
  float alpha = max(fill, track * 0.08);
  vec3 lit = mix(accent_color, body_color, (p.y - low.y) / tall * 0.75);
  return vec4(mix(accent_color, lit, fill) * alpha, alpha);
}

void main()
{
  vec2 at = gl_FragCoord.xy + offset;
  vec4 ink = count > 0 ? bars(at - bars_at) : texelFetch(source, ivec2(at), 0);
  float u = (at.x + 0.35 * (size.y - at.y)) / (size.x + 0.35 * size.y);
  float gleam = exp(-pow((u - shine) / 0.045, 2.0));
  vec3 straight = ink.a > 0.0 ? ink.rgb / ink.a : vec3(0.0);
  color = vec4(mix(straight, vec3(1.0), clamp(gleam * 0.8, 0.0, 1.0)), ink.a * shown);
}

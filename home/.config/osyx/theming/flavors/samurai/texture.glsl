const Finish FINISH = Finish(0.0022, 0.14, 1.0, 0.0, 0.22);

vec3 surface(vec2 p)
{
  float fine = 0.6 * noise(vec2(p.x * 3.0, p.y * 70.0)) +
               0.4 * noise(vec2(p.x * 7.0, p.y * 130.0));
  return vec3(fine, 1.0, 0.82 + 0.30 * fine);
}

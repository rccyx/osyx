#include "../command.h"
#include "render.h"

#include <math.h>
#include <stdio.h>

#define PI 3.14159265358979323846

struct arc
{
  char text[160];
};

static void arc_(int frame, struct arc* arc)
{
  const double phase = 2 * PI * frame / RENDER_FRAMES;
  const double center = 39.5;
  const double radius = 31.5;

  snprintf(arc->text, sizeof arc->text,
           "stroke-linecap round path 'M %f,%f A %f,%f 0 0,1 %f,%f'",
           center + radius * cos(phase), center + radius * sin(phase), radius,
           radius, center + radius * cos(phase + 1.4),
           center + radius * sin(phase + 1.4));
}

static struct status frame_(const struct theme* theme, int frame)
{
  char name[48];
  char ring[16];
  struct arc arc;
  struct target output;

  snprintf(name, sizeof name, "plymouth/spinner-%d.png", frame);
  snprintf(ring, sizeof ring, "%s24", theme->accent);

  arc_(frame, &arc);

  const struct status status =
      render_target((struct join){theme->output.text, name}, &output);
  if (status.code != STATUS_OK) {
    return status;
  }

  const char* const argv[] = {
      "magick",    "-size",       "79x79",
      "xc:none",   "-fill",       "none",
      "-stroke",   ring,          "-strokewidth",
      "2",         "-draw",       "circle 39.5,39.5 71,39.5",
      "-stroke",   theme->accent, "-draw",
      arc.text,    "(",           theme->logo.text,
      "-resize",   "35x35",       ")",
      "-gravity",  "center",      "-compose",
      "Over",      "-composite",  "-strip",
      output.text, NULL,
  };

  return command_run(argv);
}

struct status render_splash(const struct theme* theme)
{
  struct status status = status_ok();

  for (int frame = 0; status.code == STATUS_OK && frame < RENDER_FRAMES;
       ++frame)
  {
    status = frame_(theme, frame);
  }

  return status;
}
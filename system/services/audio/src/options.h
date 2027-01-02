#ifndef AUDIO_OPTIONS_H
#define AUDIO_OPTIONS_H
#include "settings.h"

struct audio_options
{
  // which of the two says when it switches to another device
  bool speaker, microphone;
};

struct section audio_section(struct audio_options* values);
#endif

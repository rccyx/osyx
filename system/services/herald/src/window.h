#ifndef HERALD_WINDOW_H
#define HERALD_WINDOW_H

#include "changes.h"

#include <stddef.h>
#include <sys/types.h>
#include <systemd/sd-event.h>

enum
{
  MAX_ANSWER = 4096
};

struct window_setup
{
  sd_event* event;
  char* program;
  // one line from the window, without its newline
  void (*heard)(void* data, const char* line);
  // the window died and took everything on screen with it
  void (*lost)(void* data);
  void* data;
};

// when it last went down, and the time before that. zero when it didn't
struct crashes
{
  instant last, earlier;
};

// the program that draws. it stays open and hidden, and its standard input is
// one end of a private line, a JSON object per line in both directions
struct window
{
  struct window_setup setup;
  // zero while it isn't running
  pid_t pid;
  int line;
  sd_event_source* source;
  char* unsent;
  size_t unsent_size, sent;
  char answer[MAX_ANSWER];
  size_t answer_size;
  struct crashes crashes;
};

// a window that won't start is reported, not returned. cards still reach the
// history without it
void window_open(struct window* window, struct window_setup setup);
void window_close(struct window* window);
// starts it again after it was given up on, or returns a negative errno
__attribute__((warn_unused_result)) int window_wake(struct window* window);
// queues one line, and does nothing while no window runs. what can't be sent
// is reported here, nobody could do more about it
void window_send(struct window* window, const char* line);
#endif

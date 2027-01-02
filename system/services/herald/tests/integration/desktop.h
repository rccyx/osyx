#ifndef HERALD_TEST_DESKTOP_H
#define HERALD_TEST_DESKTOP_H

#include <stdbool.h>
#include <stdint.h>
#include <sys/types.h>
#include <systemd/sd-bus.h>

// the real herald with a fake window. the window writes down what it's told
// and says what a test makes it say
struct desktop
{
  char folder[32];
  char* herald;
  pid_t pid;
  int say;
};

// has to run first in main, the fake window is this same program
void become_window(void);

struct desktop open_desktop(char* herald);
void start_herald(struct desktop* desktop);
// checks that it left without an error
void stop_herald(struct desktop* desktop);
void close_desktop(struct desktop* desktop);

// one line from the window. "die" makes it crash
void say(const struct desktop* desktop, const char* line);
// true once the window was told this, false after 5 seconds without it
bool told(const struct desktop* desktop, const char* text);
// how often the window was told this so far
unsigned times_told(const struct desktop* desktop, const char* text);
// true when the history on disk has this right now, wiped cards don't count
bool saved(const struct desktop* desktop, const char* text);

// what one program heard back
struct program
{
  sd_bus* bus;
  uint32_t clicked, closed, reason;
};

struct sample
{
  const char *name, *title, *body;
  uint32_t replaces;
  int urgency;
  bool transient;
  // milliseconds, zero stays until it's clicked
  int timeout;
};

void open_program(struct program* program);
void close_program(struct program* program);
uint32_t send_card(const struct program* program, struct sample sample);
// a negative errno when herald refuses
int recall(const struct program* program, uint32_t id);
// true once a signal closed this card, false after 1 second
bool heard_close(struct program* program, uint32_t id);

int set_dnd(const struct program* program, const char* dnd);
// writes system.toml, herald reads it by itself
void configure(const struct desktop* desktop, const char* toml);
void toggle_center(const struct program* program);
#endif

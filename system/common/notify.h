#ifndef SERVICES_NOTIFY_H
#define SERVICES_NOTIFY_H
#include <stdbool.h>
#include <sys/types.h>

struct notification
{
  char* app;
  char* body;
  const char* tag;
  unsigned seconds;
  bool transient, urgent;
  struct activity* activity;
};

// the caller reaps the returned child, or receives a negative errno
__attribute__((warn_unused_result)) int
start_notice(struct notification notice);
enum delivery
{
  DELIVERED,
  DELIVERY_FAILED
};
__attribute__((warn_unused_result)) enum delivery finish_notice(pid_t child,
                                                                bool expired);
__attribute__((warn_unused_result)) enum delivery
send_notice(struct notification notice);
#endif

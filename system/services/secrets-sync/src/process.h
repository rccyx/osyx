#ifndef SYNC_PROCESS_H
#define SYNC_PROCESS_H

#include <stddef.h>

struct child
{
  int status;
  int output;
  int error;
  int launch_error;
};

void cancel_processes(void);
// borrows input and returns owned streams on success
__attribute__((warn_unused_result)) struct child run(const char* const args[],
                                                     int input);
// caller frees the buffer. length excludes the trailing NUL
__attribute__((warn_unused_result)) char* read_stream(int fd, size_t* length);
void close_child(struct child* child);

#endif

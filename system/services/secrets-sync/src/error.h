#ifndef SYNC_ERROR_H
#define SYNC_ERROR_H

enum failure
{
  SUCCESS,
  IO_FAILURE,
  GIT_FAILURE,
  PUSH_FAILED,
  NO_BRANCH,
  INVALID_MARKER,
  KEY_UNAVAILABLE,
  PARTIAL_SYNC,
  UNSAFE_HISTORY,
  STOPPED
};

void report(const char* message);
enum failure io_failure(const char* operation);
void report_exit(const char* operation, int code);

#endif

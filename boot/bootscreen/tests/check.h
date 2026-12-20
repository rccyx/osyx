#ifndef BOOTSCREEN_TEST_CHECK_H
#define BOOTSCREEN_TEST_CHECK_H
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#define check(condition)                                                       \
  do {                                                                         \
    if (!(condition)) {                                                        \
      dprintf(STDERR_FILENO, "%s:%d: %s\n", __FILE__, __LINE__, #condition);   \
      exit(EXIT_FAILURE);                                                      \
    }                                                                          \
  } while (0)

#endif

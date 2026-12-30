#ifndef WARDEN_PROMPT_REQUEST_HPP
#define WARDEN_PROMPT_REQUEST_HPP

#include <QString>
#include <sys/types.h>

namespace warden {

struct Request
{
  QString cookie;
  QString pid;
  uid_t user{};
  QString account;
  QString app;
  QString reason;
};

}

#endif

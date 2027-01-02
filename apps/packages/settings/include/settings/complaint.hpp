#ifndef OSYX_SETTINGS_COMPLAINT_HPP
#define OSYX_SETTINGS_COMPLAINT_HPP

#include <QString>

namespace osyx::settings {

struct Complaint
{
  QString file;
  QString reason;
};

void complain(const Complaint& complaint);

}

#endif

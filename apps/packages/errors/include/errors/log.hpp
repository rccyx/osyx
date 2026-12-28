#ifndef OSYX_ERRORS_LOG_HPP
#define OSYX_ERRORS_LOG_HPP

#include <string_view>

namespace osyx::errors {

void keep(std::string_view app, std::string_view message);
void report(std::string_view app, std::string_view message);

}

#endif

#ifndef WARDEN_CALLER_HPP
#define WARDEN_CALLER_HPP

#include <QString>

namespace warden {

[[nodiscard]] QString process_name(const QString& pid);

[[nodiscard]] QString asking_app(const QString& pid, const QString& program);

}

#endif

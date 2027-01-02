#ifndef OSYX_MANAGER_HPP
#define OSYX_MANAGER_HPP

#include <QLatin1StringView>

namespace osyx::network {

inline constexpr QLatin1StringView SERVICE{"org.freedesktop.NetworkManager"};
inline constexpr QLatin1StringView PATH{"/org/freedesktop/NetworkManager"};
inline constexpr QLatin1StringView PROPERTIES{"org.freedesktop.DBus.Properties"};
inline constexpr uint FULL_CONNECTIVITY = 4;

}

#endif

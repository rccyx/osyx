#ifndef LAUNCHER_ICONS_LOOKUP_HPP
#define LAUNCHER_ICONS_LOOKUP_HPP

#include <QString>
#include <QStringList>
#include <QUrl>

namespace launcher {

[[nodiscard]] bool valid_icon(const QString& name);
[[nodiscard]] QUrl resolve_icon(const QStringList& directories,
                                const QString& basename);

}

#endif

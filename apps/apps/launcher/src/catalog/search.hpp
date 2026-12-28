#ifndef LAUNCHER_CATALOG_SEARCH_HPP
#define LAUNCHER_CATALOG_SEARCH_HPP

#include "config/config.hpp"

#include <QString>
#include <QVector>
#include <QtTypes>

namespace launcher {

[[nodiscard]] QVector<qsizetype> matches(const QVector<App>& apps,
                                         const QString& query);

}

#endif

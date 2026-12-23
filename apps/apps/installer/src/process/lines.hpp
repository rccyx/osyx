#ifndef OSYX_LINES_HPP
#define OSYX_LINES_HPP

#include <QByteArray>
#include <QStringList>

namespace osyx::process {

[[nodiscard]] QStringList take_lines(QByteArray& buffer);

}

#endif

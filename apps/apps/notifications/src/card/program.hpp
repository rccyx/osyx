#ifndef NOTIFICATIONS_CARD_PROGRAM_HPP
#define NOTIFICATIONS_CARD_PROGRAM_HPP

#include <QList>
#include <QString>

namespace notifications {

struct Program
{
  QString name;
  bool terminal{false};
};

[[nodiscard]] QList<Program> installed_programs(const QString& app);

}

#endif

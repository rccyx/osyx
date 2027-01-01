#include "secrets.hpp"

#include <QRandomGenerator>
#include <QString>
#include <QStringList>

namespace osyx {

namespace {

constexpr int KEY_GROUPS = 8;
constexpr int KEY_GROUP_DIGITS = 6;
constexpr quint32 KEY_GROUP_LIMIT = 1'000'000;
constexpr int CODE_DIGITS = 8;
constexpr quint32 CODE_LIMIT = 100'000'000;

QString _digits(quint32 limit, int width)
{
  const quint32 number = QRandomGenerator::system()->bounded(limit);
  return QString::number(number).rightJustified(width, '0');
}

}

QString recovery_key()
{
  QStringList groups;
  for (int group = 0; group < KEY_GROUPS; ++group) {
    groups << _digits(KEY_GROUP_LIMIT, KEY_GROUP_DIGITS);
  }
  return groups.join('-');
}

QString enroll_code()
{
  return _digits(CODE_LIMIT, CODE_DIGITS);
}

}

#ifndef VOICE_APP_TIME_HPP
#define VOICE_APP_TIME_HPP

#include <QObject>
#include <QString>

namespace voice {

class Time final : public QObject
{
  Q_OBJECT
public:
  using QObject::QObject;

  Q_INVOKABLE [[nodiscard]] static QString digits(double seconds);
  Q_INVOKABLE [[nodiscard]] static QString tenths(double seconds);
  Q_INVOKABLE [[nodiscard]] static QString length(double seconds);
};

}

#endif

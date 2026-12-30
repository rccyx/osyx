#ifndef WARDEN_PROMPT_ATTEMPT_HPP
#define WARDEN_PROMPT_ATTEMPT_HPP

#include "prompt/request.hpp"

#include <QObject>
#include <QString>
#include <functional>
#include <memory>

namespace warden {

class Attempt : public QObject
{
  Q_OBJECT
public:
  virtual void cancel() = 0;

Q_SIGNALS:
  void passwordRefused();
  void fingerReady();
  void fingerMissed();
  void ended(bool granted);
};

using StartAttempt = std::function<std::unique_ptr<Attempt>(
    const Request& request, const QString& password)>;

}

#endif

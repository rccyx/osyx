#ifndef NOTIFICATIONS_TESTS_WIRE_HPP
#define NOTIFICATIONS_TESTS_WIRE_HPP

#include "harness/check.hpp"

#include <QByteArray>
#include <QLocalSocket>
#include <QTest>
#include <array>
#include <sys/socket.h>

class Wire final
{
private:
  std::array<int, 2> _ends{};
  QLocalSocket _herald;

public:
  Wire()
  {
    check(socketpair(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0, _ends.data()) == 0);
    check(_herald.setSocketDescriptor(_ends.front()));
  }
  [[nodiscard]] int window() const
  {
    return _ends.back();
  }
  void say(const QByteArray& line)
  {
    _herald.write(line + '\n');
    check(_herald.flush());
  }
  [[nodiscard]] QByteArray hear()
  {
    check(QTest::qWaitFor([this] { return _herald.canReadLine(); }));
    return _herald.readLine();
  }
  [[nodiscard]] QLocalSocket& herald()
  {
    return _herald;
  }
};

#endif

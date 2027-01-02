#include "harness/wire.hpp"

#include "harness/check.hpp"
#include "herald/herald.hpp"
#include "icons/icons.hpp"

#include <QCoreApplication>
#include <QSignalSpy>
#include <ryx/ryx.hpp>

namespace {
void _listen(notifications::Herald& herald, const Wire& wire)
{
  check(herald.listen(wire.window())
            .match([] { return true; },
                   ryx::on<"HeraldMissing">([](const auto&) { return false; })));
}

void answers_are_one_line_each()
{
  Wire wire;
  notifications::Herald herald{osyx::icons::Icons()};
  _listen(herald, wire);
  herald.click(3);
  herald.hover(4, true);
  herald.clear();
  check(wire.hear() == "{\"id\":3,\"type\":\"click\"}\n");
  check(wire.hear() == "{\"id\":4,\"inside\":true,\"type\":\"hover\"}\n");
  check(wire.hear() == "{\"type\":\"clear\"}\n");
}

void a_broken_line_doesnt_stop_the_next_one()
{
  Wire wire;
  notifications::Herald herald{osyx::icons::Icons()};
  _listen(herald, wire);
  const QSignalSpy toggled(&herald, &notifications::Herald::toggled);
  wire.say("not json");
  wire.say(R"({"type":"center"})");
  check(QTest::qWaitFor([&toggled] { return toggled.size() == 1; }));
}

void it_notices_when_herald_leaves()
{
  Wire wire;
  notifications::Herald herald{osyx::icons::Icons()};
  _listen(herald, wire);
  const QSignalSpy left(&herald, &notifications::Herald::left);
  wire.herald().disconnectFromServer();
  check(QTest::qWaitFor([&left] { return left.size() == 1; }));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  answers_are_one_line_each();
  a_broken_line_doesnt_stop_the_next_one();
  it_notices_when_herald_leaves();
}

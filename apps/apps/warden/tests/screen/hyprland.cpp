#include "screen/hyprland.hpp"

#include "harness/check.hpp"
#include "screen/view.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QLocalServer>
#include <QLocalSocket>
#include <QTemporaryDir>
#include <QtCore/qtenvironmentvariables.h>
#include <memory>
#include <thread>

namespace {
using warden::View;
using warden::screen::ask_hyprland;

View _when_it_says(const QByteArray& answer)
{
  const QTemporaryDir folder;
  const auto path = folder.filePath("socket");
  QLocalServer server;
  check(server.listen(path));
  View seen{};
  std::thread asker([&seen, path] { seen = ask_hyprland(path); });
  check(server.waitForNewConnection(5000));
  const std::unique_ptr<QLocalSocket> client(server.nextPendingConnection());
  check(client->waitForReadyRead(5000) && client->readAll() == "j/locked");
  client->write(answer);
  client->waitForBytesWritten(5000);
  asker.join();
  return seen;
}

void answer_decides_what_you_can_see()
{
  check(_when_it_says(R"({"locked": false})") == View::in_front);
  check(_when_it_says(R"({"locked": true})") == View::locked);
}

void unclear_answer_counts_as_locked()
{
  check(_when_it_says("unknown request") == View::locked);
  check(_when_it_says("") == View::locked);
}

void no_hyprland_means_away()
{
  check(ask_hyprland("/nowhere/socket") == View::away);
  qunsetenv("HYPRLAND_INSTANCE_SIGNATURE");
  check(warden::screen::look() == View::away);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  answer_decides_what_you_can_see();
  unclear_answer_counts_as_locked();
  no_hyprland_means_away();
}

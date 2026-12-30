#include "polkit/refusal.hpp"

#include "harness/check.hpp"

#include <QCoreApplication>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QTemporaryDir>
#include <QtCore/qtenvironmentvariables.h>

namespace {
void refusal_names_the_program_it_was_for()
{
  const QTemporaryDir runtime;
  qputenv("XDG_RUNTIME_DIR", runtime.path().toUtf8());
  const auto pid = QString::number(QCoreApplication::applicationPid());
  warden::polkit::note_refusal(pid);
  QFile note(runtime.filePath("warden.refused"));
  check(note.open(QIODevice::ReadOnly));
  const auto words = QString::fromUtf8(note.readAll()).split(' ');
  check(words.size() == 2 && words.at(0) == pid);
  check(words.at(1).toULongLong() > 0);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  refusal_names_the_program_it_was_for();
}

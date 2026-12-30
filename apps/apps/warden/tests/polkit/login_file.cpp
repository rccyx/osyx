#include "harness/check.hpp"
#include "polkit/session.hpp"

#include <QFile>
#include <QIODevice>
#include <QString>
#include <QStringList>

namespace {
QStringList _auth_lines()
{
  QFile file(QStringLiteral(WARDEN_SOURCE_DIR "/pam/polkit-1"));
  check(file.open(QIODevice::ReadOnly));
  QStringList lines;
  for (const auto& line : QString::fromUtf8(file.readAll()).split('\n')) {
    if (line.startsWith("auth") || line.startsWith("-auth")) {
      lines.push_back(line.simplified());
    }
  }
  return lines;
}

void empty_passwords_are_never_accepted()
{
  const auto lines = _auth_lines();
  check(lines.size() == 5);
  check(lines.at(0).startsWith("auth sufficient pam_unix.so"));
  check(!lines.at(0).contains("nullok"));
}

void warden_and_pam_agree_on_the_line_between_the_steps()
{
  const QString line = warden::polkit::PASSWORD_REFUSED;
  check(_auth_lines().at(1) == "auth [default=ignore] pam_echo.so " + line);
}

void account_without_a_password_stops_before_the_finger()
{
  const auto lines = _auth_lines();
  check(lines.at(2) ==
        "auth [success=die default=ignore] pam_unix.so nullok "
        "use_first_pass nodelay");
  check(lines.at(3).startsWith("-auth sufficient pam_fprintd.so"));
}

void everything_else_is_refused()
{
  check(_auth_lines().last() == "auth required pam_deny.so");
}
}

int main()
{
  empty_passwords_are_never_accepted();
  warden_and_pam_agree_on_the_line_between_the_steps();
  account_without_a_password_stops_before_the_finger();
  everything_else_is_refused();
}

#include "card/face.hpp"

#include "card/program.hpp"
#include "icons/icons.hpp"

#include <QFile>
#include <QLatin1StringView>
#include <QList>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <algorithm>

namespace notifications {
namespace {

constexpr QLatin1StringView NOBODY{"notify-send"};

bool _is_terminal(const QList<Program>& programs)
{
  return std::ranges::any_of(programs, &Program::terminal);
}

QUrl _sent_picture(const QString& icon)
{
  const QUrl url(icon);
  const auto path = url.isLocalFile() ? url.toLocalFile() : icon;
  return path.startsWith('/') && QFile::exists(path) ? QUrl::fromLocalFile(path)
                                                     : QUrl();
}

QStringList _names(const Sender& sender, const QList<Program>& programs)
{
  QStringList names;
  if (_is_terminal(programs)) {
    names.append(sender.title.section(' ', 0, 0, QString::SectionSkipEmpty));
  }
  names.append(sender.app);
  for (const auto& program : programs) {
    names.append(program.name);
  }
  return names;
}

QString _first_icon(const QStringList& names, const osyx::icons::Icons& icons)
{
  for (const auto& name : names) {
    if (auto icon = icons.of_program(name); !icon.isEmpty()) {
      return icon;
    }
  }
  return {};
}

QString _letter(const Sender& sender)
{
  const auto& name = sender.site.isEmpty() ? sender.app : sender.site;
  return name == NOBODY ? QString() : name.trimmed().left(1).toUpper();
}

}

Face find_face(const Sender& sender, const osyx::icons::Icons& icons)
{
  Face face{.icon = {}, .picture = {}, .letter = _letter(sender)};
  const auto programs = installed_programs(sender.app);
  face.icon = sender.site.isEmpty() ? _first_icon(_names(sender, programs), icons)
                                    : icons.of_site(sender.site);
  if (!face.icon.isEmpty()) {
    return face;
  }
  face.picture = _sent_picture(sender.icon);
  if (!face.picture.isEmpty()) {
    return face;
  }
  face.icon = _first_icon({sender.app, sender.icon}, icons);
  return face;
}

}

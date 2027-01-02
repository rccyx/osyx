#ifndef NOTIFICATIONS_CARD_FACE_HPP
#define NOTIFICATIONS_CARD_FACE_HPP

#include "icons/icons.hpp"

#include <QString>
#include <QUrl>

namespace notifications {

struct Sender
{
  QString app;
  QString site;
  QString icon;
  QString title;
};

struct Face
{
  QString icon;
  QUrl picture;
  QString letter;
};

[[nodiscard]] Face find_face(const Sender& sender,
                             const osyx::icons::Icons& icons);

}

#endif

#ifndef NOTIFICATIONS_WINDOW_STONE_HPP
#define NOTIFICATIONS_WINDOW_STONE_HPP

#include <QObject>
#include <QString>
#include <QUrl>

namespace notifications {

class Stone final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QUrl picture READ picture NOTIFY changed)
private:
  QString _path;
  QString _problem;
  QUrl _picture;

public:
  explicit Stone(QString path);

  [[nodiscard]] QUrl picture() const;
  void refresh();

Q_SIGNALS:
  void changed();

private:
  void _use(const QUrl& picture);
  void _warn(const QString& problem);
};

}

#endif

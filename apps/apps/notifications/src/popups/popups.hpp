#ifndef NOTIFICATIONS_POPUPS_POPUPS_HPP
#define NOTIFICATIONS_POPUPS_POPUPS_HPP

#include "card/card.hpp"

#include <QAbstractListModel>
#include <QByteArray>
#include <QHash>
#include <QList>
#include <QModelIndex>
#include <QObject>
#include <QTimer>
#include <QVariant>
#include <QtTypes>
#include <optional>

namespace notifications {

class Popups final : public QAbstractListModel
{
  Q_OBJECT
  Q_PROPERTY(int shown READ shown NOTIFY changed)
  Q_PROPERTY(int more READ more NOTIFY changed)
private:
  QList<Card> _cards;
  QTimer _second;
  int _shown{0};
  std::optional<quint32> _hovered;

public:
  static constexpr int MOST = 5;

  Popups();

  [[nodiscard]] int rowCount(const QModelIndex& parent = {}) const override;
  [[nodiscard]] QVariant data(const QModelIndex& index, int role) const override;
  [[nodiscard]] QHash<int, QByteArray> roleNames() const override;
  [[nodiscard]] int shown() const;
  [[nodiscard]] int more() const;

  void show(const Card& card);
  void hide(quint32 id);
  void clear();

  Q_INVOKABLE void click(quint32 id);
  Q_INVOKABLE void dismiss(quint32 id);
  Q_INVOKABLE void hover(quint32 id, bool inside);
  Q_INVOKABLE void open_center();

Q_SIGNALS:
  void changed();
  void clicked(quint32 id);
  void dismissed(quint32 id);
  void hovered(quint32 id, bool inside);
  void centerWanted();

private:
  void _make_room();
  void _show_next();
  void _tell();
  void _age();
};

}

#endif

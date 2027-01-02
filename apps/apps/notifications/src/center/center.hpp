#ifndef NOTIFICATIONS_CENTER_CENTER_HPP
#define NOTIFICATIONS_CENTER_CENTER_HPP

#include "card/card.hpp"
#include "center/stack.hpp"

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

class Center final : public QAbstractListModel
{
  Q_OBJECT
  Q_PROPERTY(bool open READ is_open NOTIFY openChanged)
  Q_PROPERTY(bool filled READ is_filled NOTIFY filledChanged)
private:
  struct Place
  {
    qsizetype stack;
    qsizetype depth;
  };

  QList<Stack> _stacks;
  QList<Place> _places;
  QTimer _second;
  bool _open{false};
  bool _filled{false};

public:
  Center();

  [[nodiscard]] int rowCount(const QModelIndex& parent = {}) const override;
  [[nodiscard]] QVariant data(const QModelIndex& index, int role) const override;
  [[nodiscard]] QHash<int, QByteArray> roleNames() const override;
  [[nodiscard]] bool is_open() const;
  [[nodiscard]] bool is_filled() const;

  void toggle();
  void fill(const QList<Card>& oldest_first);
  void add(const Card& card);
  void hide(quint32 id);

  Q_INVOKABLE void click(int row);
  Q_INVOKABLE void remove(int row);
  Q_INVOKABLE void fold(int row);
  Q_INVOKABLE void clear();
  Q_INVOKABLE void close();
  Q_INVOKABLE void forget();

Q_SIGNALS:
  void openChanged();
  void filledChanged();
  void wanted();
  void clicked(quint32 id);
  void removed(quint32 id);
  void cleared();

private:
  [[nodiscard]] bool _has(int row) const;
  [[nodiscard]] const Stack& _stack_at(int row) const;
  [[nodiscard]] int _first_row(qsizetype stack) const;
  [[nodiscard]] std::optional<Place> _find(quint32 id) const;
  void _lay_out();
  void _refresh(qsizetype stack);
  void _unfold(int row);
  void _join(const Card& card);
  void _drop(Place place);
  void _drop_stack(int row);
  void _replace(const QList<Card>& newest_first);
  void _set_filled(bool filled);
  void _age();
};

}

#endif

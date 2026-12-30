#ifndef VOICE_LIBRARY_RECORDINGS_HPP
#define VOICE_LIBRARY_RECORDINGS_HPP

#include "audio/meter.hpp"
#include "library/recording.hpp"

#include <QAbstractListModel>
#include <QByteArray>
#include <QHash>
#include <QList>
#include <QString>
#include <QVariant>
#include <QVariantMap>
#include <cstdint>
#include <optional>

namespace voice {

class Recordings final : public QAbstractListModel
{
  Q_OBJECT
  Q_PROPERTY(int count READ count NOTIFY count_changed)
  Q_PROPERTY(QString summary READ summary NOTIFY count_changed)
private:
  enum class Role : std::uint16_t
  {
    name = Qt::UserRole + 1,
    date,
    seconds,
    wave,
  };

  QList<Recording> _recordings;

public:
  explicit Recordings(QList<Recording> recordings);

  [[nodiscard]] int rowCount(const QModelIndex& parent) const override;
  [[nodiscard]] QVariant data(const QModelIndex& index, int role) const override;
  [[nodiscard]] QHash<int, QByteArray> roleNames() const override;

  [[nodiscard]] int count() const;
  [[nodiscard]] QString summary() const;
  [[nodiscard]] std::optional<int> row(const QString& name) const;
  [[nodiscard]] bool has(int row) const;
  [[nodiscard]] const Recording& at(int row) const;
  [[nodiscard]] QVariantMap details(const QString& name) const;

  void add(const Recording& recording);
  void remove(int row);
  void rename(int row, const QString& name);
  void set_waveform(int row, const audio::Waveform& waveform);

Q_SIGNALS:
  void count_changed();
  void added(int row);
};

}

#endif

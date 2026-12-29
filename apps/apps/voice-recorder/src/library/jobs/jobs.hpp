#ifndef VOICE_LIBRARY_JOBS_JOBS_HPP
#define VOICE_LIBRARY_JOBS_JOBS_HPP

#include "audio/meter.hpp"
#include "audio/parts.hpp"
#include "library/folder.hpp"

#include <QObject>
#include <QString>
#include <QThreadPool>
#include <atomic>
#include <ryx/result.hpp>

namespace voice {

struct Edit
{
  QString recording;
  QString wanted_name;
  audio::Parts parts;
};

class Jobs final : public QObject
{
  Q_OBJECT
private:
  struct Saved
  {
    QString name;
    audio::Waveform waveform;
  };

  Folder _folder;
  std::atomic_bool _stop{false};
  QThreadPool _measuring;
  QThreadPool _cutting;

public:
  explicit Jobs(const Folder& folder);
  ~Jobs() override;
  Jobs(const Jobs&) = delete;
  Jobs& operator=(const Jobs&) = delete;
  Jobs(Jobs&&) = delete;
  Jobs& operator=(Jobs&&) = delete;

  void measure(const QString& name);
  void cut(const Edit& edit);

Q_SIGNALS:
  void measured(const QString& name, const voice::audio::Waveform& waveform);
  void cut_saved(const QString& name, const voice::audio::Waveform& waveform);
  void said(const QString& message);

private:
  [[nodiscard]] ryx::Result<Saved, QString> _save(const Edit& edit) const;
};

}

#endif

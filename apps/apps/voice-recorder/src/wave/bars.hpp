#ifndef VOICE_WAVE_BARS_HPP
#define VOICE_WAVE_BARS_HPP

#include "wave/bar.hpp"

#include <QColor>
#include <QList>
#include <QQuickItem>
#include <vector>

namespace voice {

class Bars : public QQuickItem
{
  Q_OBJECT
  Q_PROPERTY(QList<float> levels MEMBER _levels WRITE set_levels NOTIFY changed)
  Q_PROPERTY(QColor accent MEMBER _accent NOTIFY changed)
  Q_PROPERTY(QColor muted MEMBER _muted NOTIFY changed)
  Q_PROPERTY(double pixel MEMBER _pixel NOTIFY changed)
protected:
  QList<float> _levels;
  QColor _accent;
  QColor _muted;

private:
  double _pixel{1};

public:
  Bars();
  void set_levels(const QList<float>& levels);

Q_SIGNALS:
  void changed();

protected:
  [[nodiscard]] virtual std::vector<Bar> bars() const = 0;
  QSGNode* updatePaintNode(QSGNode* old, UpdatePaintNodeData* data) override;
};

struct Window
{
  double from{};
  double count{1};
};

[[nodiscard]] double loudest(const QList<float>& levels, const Window& window);

}

#endif

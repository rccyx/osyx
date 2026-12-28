#ifndef LAUNCHER_CATALOG_CATALOG_HPP
#define LAUNCHER_CATALOG_CATALOG_HPP

#include "catalog/grid.hpp" // IWYU pragma: export
#include "config/config.hpp"

#include <QPoint>
#include <QRectF>
#include <QString>
#include <QVector>
#include <QtTypes>

namespace launcher {

class Catalog final
{
private:
  QVector<App> _apps;
  QVector<qsizetype> _matches;
  QString _query;
  int _page{0};

public:
  explicit Catalog(QVector<App> apps);
  void search(const QString& query);
  void set_page(int requested);
  [[nodiscard]] int count() const;
  [[nodiscard]] int total() const;
  [[nodiscard]] int page() const;
  [[nodiscard]] int pages() const;
  [[nodiscard]] int visible_count() const;
  [[nodiscard]] bool featured() const;
  [[nodiscard]] bool searching() const;
  [[nodiscard]] const App* at(int local_index) const;
  [[nodiscard]] int neighbor(int selected, QPoint direction) const;
  [[nodiscard]] QRectF tile(int local_index) const;
};

}

#endif

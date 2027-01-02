#ifndef NOTIFICATIONS_TESTS_ITEM_HPP
#define NOTIFICATIONS_TESTS_ITEM_HPP

#include <QQuickItem>
#include <QString>

[[nodiscard]] inline QQuickItem* find(QQuickItem* parent, const QString& name)
{
  for (auto* child : parent->childItems()) {
    if (child->objectName() == name) {
      return child;
    }
    if (auto* found = find(child, name)) {
      return found;
    }
  }
  return nullptr;
}

#endif

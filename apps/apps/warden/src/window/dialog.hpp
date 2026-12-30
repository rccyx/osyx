#ifndef WARDEN_WINDOW_DIALOG_HPP
#define WARDEN_WINDOW_DIALOG_HPP

#include <QObject>
#include <QString>
#include <QStringList>

namespace warden {

class Dialog : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QString icon READ icon NOTIFY viewChanged)
  Q_PROPERTY(QString title READ title NOTIFY viewChanged)
  Q_PROPERTY(QString reason READ reason NOTIFY viewChanged)
  Q_PROPERTY(QString placeholder READ placeholder NOTIFY viewChanged)
  Q_PROPERTY(QStringList choices READ choices NOTIFY viewChanged)
  Q_PROPERTY(bool waiting READ is_waiting NOTIFY viewChanged)
  Q_PROPERTY(bool missed READ is_missed NOTIFY viewChanged)
  Q_PROPERTY(bool typing READ is_typing NOTIFY viewChanged)
  Q_PROPERTY(bool wrong READ is_wrong NOTIFY viewChanged)
  Q_PROPERTY(bool checking READ is_checking NOTIFY viewChanged)
  Q_PROPERTY(bool busy READ is_busy NOTIFY viewChanged)
  Q_PROPERTY(bool accepted READ is_accepted NOTIFY viewChanged)
public:
  using QObject::QObject;

  [[nodiscard]] virtual QString icon() const = 0;
  [[nodiscard]] virtual QString title() const = 0;
  [[nodiscard]] virtual QString reason() const = 0;
  [[nodiscard]] virtual QString placeholder() const = 0;
  [[nodiscard]] virtual QStringList choices() const = 0;
  [[nodiscard]] virtual bool is_waiting() const = 0;
  [[nodiscard]] virtual bool is_missed() const = 0;
  [[nodiscard]] virtual bool is_typing() const = 0;
  [[nodiscard]] virtual bool is_wrong() const = 0;
  [[nodiscard]] virtual bool is_checking() const = 0;
  [[nodiscard]] virtual bool is_busy() const = 0;
  [[nodiscard]] virtual bool is_accepted() const = 0;

  Q_INVOKABLE virtual void type() = 0;
  Q_INVOKABLE virtual void toggle() = 0;
  Q_INVOKABLE virtual void back() = 0;
  Q_INVOKABLE virtual void submit(const QString& password) = 0;
  Q_INVOKABLE virtual void choose(int choice) = 0;
  Q_INVOKABLE virtual void cancel() = 0;

Q_SIGNALS:
  void viewChanged();
  void refused();
  void cleared();
  void closeRequested();
};

}

#endif

#include "herald/message.hpp"

#include "harness/check.hpp"
#include "icons/icons.hpp"

#include <QByteArray>
#include <variant>

namespace {
auto _read(const QByteArray& line)
{
  return notifications::read_message(line, osyx::icons::Icons());
}

void a_card_keeps_what_herald_said()
{
  const auto message = _read(
      R"({"type":"card","popup":true,"kept":false,"stays":true,"card":{"id":7,"time":9,)"
      R"("app":"usb","title":"Copying","body":"3 GB","icon":"","urgent":true,)"
      R"("progress":65}})");
  check(message.has_value());
  const auto* arrived = std::get_if<notifications::Arrived>(&*message);
  check(arrived != nullptr && arrived->popup && !arrived->card.kept);
  check(arrived->card.stays);
  check(arrived->card.id == 7 && arrived->card.time == 9);
  check(arrived->card.title == "Copying" && arrived->card.body == "3 GB");
  check(arrived->card.urgent && arrived->card.progress == 65);
}

void a_saved_history_stays_in_order()
{
  const auto message = _read(
      R"({"type":"history","cards":[{"id":1,"title":"a"},{"id":2,"title":"b"}]})");
  check(message.has_value());
  const auto* history = std::get_if<notifications::History>(&*message);
  check(history != nullptr && history->cards.size() == 2);
  check(history->cards.at(0).id == 1 && history->cards.at(1).id == 2);
  check(history->cards.at(0).kept && !history->cards.at(0).progress);
}

void hide_and_center_are_understood()
{
  const auto hidden = _read(R"({"type":"hide","id":4})");
  check(hidden && std::get<notifications::Hidden>(*hidden).id == 4);
  const auto toggled = _read(R"({"type":"center"})");
  check(toggled && std::holds_alternative<notifications::Toggled>(*toggled));
}

void broken_lines_say_why()
{
  for (const auto* line :
       {"{", "{}", R"({"type":"dance"})", R"({"type":"hide","id":0})",
        R"({"type":"card","card":{"title":"no id"}})",
        R"({"type":"history","cards":[{"id":1}]})"})
  {
    const auto message = _read(line);
    check(!message.has_value() && !message.error().isEmpty());
  }
}
}

int main()
{
  a_card_keeps_what_herald_said();
  a_saved_history_stays_in_order();
  hide_and_center_are_understood();
  broken_lines_say_why();
}

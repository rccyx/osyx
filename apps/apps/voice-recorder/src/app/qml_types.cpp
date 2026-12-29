#include "app/qml_types.hpp"

#include "app/time.hpp"
#include "wave/strip.hpp"
#include "wave/tape.hpp"
#include "wave/thumb.hpp"

#include <QJSEngine>
#include <QQmlEngine>
#include <memory>
#include <qqml.h>

namespace voice {

void register_types()
{
  qmlRegisterType<Tape>("voice", 1, 0, "Tape");
  qmlRegisterType<Strip>("voice", 1, 0, "Strip");
  qmlRegisterType<Thumb>("voice", 1, 0, "Thumb");
  qmlRegisterSingletonType<Time>("voice", 1, 0, "Time",
                                 [](QQmlEngine* engine, QJSEngine*) {
                                   return std::make_unique<Time>(engine).release();
                                 });
}

}

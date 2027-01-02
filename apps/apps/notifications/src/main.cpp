#include "app/app.hpp"
#include "errors/qt_log.hpp"

int main(int argc, char** argv)
{
  osyx::errors::start_log("notifications");
  return notifications::run(argc, argv);
}

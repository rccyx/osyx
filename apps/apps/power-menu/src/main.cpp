#include "app/app.hpp"
#include "errors/qt_log.hpp"

int main(int argc, char** argv)
{
  osyx::errors::start_log("power-menu");
  return power::run(argc, argv);
}

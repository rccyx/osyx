#include "app/app.hpp"
#include "errors/qt_log.hpp"

int main(int argc, char** argv)
{
  osyx::errors::start_log("launcher");
  return launcher::run(argc, argv);
}

#include "app/app.hpp"
#include "errors/qt_log.hpp"

int main(int argc, char** argv)
{
  osyx::errors::start_log("warden");
  return warden::run(argc, argv);
}

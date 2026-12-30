#include "errors/qt_log.hpp"
#include "gpg/app.hpp"

int main(int argc, char** argv)
{
  osyx::errors::start_log("warden-gpg");
  return warden::gpg::run(argc, argv);
}

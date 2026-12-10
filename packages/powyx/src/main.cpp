#include "app/app.hpp"

#include <iostream>

int main(int argc, char** argv)
{
  const auto status = app::run(argc, argv);
  if (!status) {
    std::cerr << "powyx: " << status.error().message << ": " << status.error().detail << '\n';
    return 1;
  }
  return *status;
}

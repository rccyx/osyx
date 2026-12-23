#ifndef INSTALLER_TESTS_FINISH_HPP
#define INSTALLER_TESTS_FINISH_HPP

#include "harness/check.hpp"
#include "work.hpp"

#include <QCoreApplication>
#include <QDeadlineTimer>
#include <QEventLoop>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

template <class T>
ryx::task<void> keep(ryx::task<T> task, std::optional<T>* result)
{
  result->emplace(co_await std::move(task));
}

template <class T> T finish(ryx::task<T> task)
{
  std::optional<T> result;
  const osyx::Work work = osyx::Work::start(keep(std::move(task), &result));
  const QDeadlineTimer deadline(10'000);
  while (!result && !deadline.hasExpired()) {
    QCoreApplication::processEvents(QEventLoop::AllEvents, 20);
  }
  if (!result) {
    fail();
  }
  return std::move(*result);
}

#endif

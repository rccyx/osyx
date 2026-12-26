#include "machine/machine.hpp"

#include <algorithm>
#include <array>
#include <charconv>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <format>
#include <string>
#include <string_view>
#include <vector>

namespace plate {
namespace {
using Words = std::vector<std::string_view>;

std::string _without_marks(std::string_view name)
{
  std::string text(name);
  for (const std::string_view mark : {"(R)", "(TM)", "(r)", "(tm)"}) {
    for (auto at = text.find(mark); at != std::string::npos; at = text.find(mark))
    {
      text.erase(at, mark.size());
    }
  }
  return text;
}

std::string_view _without_extras(std::string_view text)
{
  for (const std::string_view extra : {"@", " with ", " w/ "}) {
    text = text.substr(0, text.find(extra));
  }
  return text;
}

Words _split(std::string_view text)
{
  Words words;
  while (!text.empty()) {
    const auto end = std::min(text.find(' '), text.size());
    if (end > 0) {
      words.push_back(text.substr(0, end));
    }
    text.remove_prefix(std::min(end + 1, text.size()));
  }
  return words;
}

std::string _join(const Words& words)
{
  std::string text;
  for (const auto word : words) {
    text += text.empty() ? "" : " ";
    text += word;
  }
  return text;
}

bool _is_noise(std::string_view word)
{
  return word == "Core" || word == "CPU" || word == "Processor" || word == "HX" ||
         word.ends_with("-Core") || word.ends_with("-Cores");
}

std::size_t _leading_digits(std::string_view text)
{
  return std::min(text.find_first_not_of("0123456789"), text.size());
}

std::string _ordinal(std::string_view digits)
{
  int number = 0;
  std::from_chars(digits.data(), digits.data() + digits.size(), number);
  constexpr std::array<std::string_view, 4> endings{"th", "st", "nd", "rd"};
  const auto teen = number % 100 >= 11 && number % 100 <= 13;
  const auto last = static_cast<std::size_t>(number % 10);
  return std::format("{}{} generation", number,
                     teen || last >= endings.size() ? "th" : endings.at(last));
}

std::string _take_announced_generation(Words& words)
{
  if (words.size() < 3 || words.at(1) != "Gen") {
    return {};
  }
  auto generation = std::format("{} generation", words.front());
  words.erase(words.begin(), words.begin() + 2);
  return generation;
}

bool _is_core_i(std::string_view word)
{
  return word.size() >= 2 && word.front() == 'i' &&
         _leading_digits(word.substr(1)) == 1 &&
         (word.size() == 2 || word.at(2) == '-');
}

std::string _core_i_generation(std::string_view model)
{
  const auto digits = _leading_digits(model);
  if (digits == 0) {
    return {};
  }
  if (digits < 4) {
    return _ordinal("1");
  }
  return _ordinal(model.substr(0, digits > 4 || model.front() == '1' ? 2 : 1));
}

std::string _take_xeon(Words& words)
{
  for (auto& word : words) {
    word = word.substr(0, word.find('-'));
  }
  const auto model = std::ranges::find(words, 4U, _leading_digits);
  if (model == words.end()) {
    return {};
  }
  const auto scalable = model - words.begin() == 3;
  auto generation = scalable ? _ordinal(model->substr(1, 1)) : std::string{};
  words.erase(model);
  return generation;
}

std::string_view _core_i_model(const Words& words, Words::const_iterator core)
{
  const auto dash = core->find('-');
  if (dash != std::string_view::npos) {
    return core->substr(dash + 1);
  }
  const auto next = core + 1;
  return next == words.end() ? std::string_view{} : *next;
}

std::string _take_intel(Words& words)
{
  if (words.size() > 2 && words.at(1) == "Xeon") {
    return _take_xeon(words);
  }
  const auto core = std::ranges::find_if(words, _is_core_i);
  if (core != words.end()) {
    auto generation = _core_i_generation(_core_i_model(words, core));
    *core = core->substr(0, 2);
    words.erase(core + 1, words.end());
    return generation;
  }
  if (words.size() < 3 || _leading_digits(words.back()) != 3) {
    return {};
  }
  auto series = std::format("Series {}", words.back().front());
  words.pop_back();
  return series;
}

std::string _take_amd(Words& words)
{
  const auto model = std::ranges::find_if(
      words, [](std::string_view word) { return _leading_digits(word) >= 3; });
  if (model == words.end()) {
    return {};
  }
  auto series = std::format("{}{} series", model->front(),
                            std::string(_leading_digits(*model) - 1, '0'));
  words.erase(model);
  return series;
}

std::string _take_generation(Words& words)
{
  if (words.empty()) {
    return {};
  }
  if (words.front() == "Intel") {
    return _take_intel(words);
  }
  return words.front() == "AMD" ? _take_amd(words) : std::string{};
}
}

Processor name_processor(std::string_view model)
{
  const auto text = _without_marks(model);
  auto words = _split(_without_extras(text));
  const auto announced = _take_announced_generation(words);
  std::erase_if(words, _is_noise);
  const auto derived = _take_generation(words);
  return {.name = _join(words),
          .generation = announced.empty() ? derived : announced};
}

std::string name_graphics(std::string_view renderer)
{
  const auto text = _without_marks(renderer);
  const auto end = std::min(text.find('/'), text.find(" ("));
  auto words = _split(std::string_view(text).substr(0, end));
  static constexpr std::array<std::string_view, 3> makers{"Intel", "NVIDIA",
                                                          "AMD"};
  const auto maker = std::ranges::find_first_of(words, makers);
  const auto brand = maker == words.end() ? std::string_view{} : *maker;
  const auto has_series = std::ranges::any_of(words, [](std::string_view word) {
    return word == "RTX" || word == "GTX" || word == "RX";
  });
  std::erase_if(words, [has_series](std::string_view word) {
    const auto family = word == "GeForce" || word == "Radeon";
    return word == "Mesa" || word == "Graphics" || word == "Laptop" ||
           word == "GPU" || std::ranges::contains(makers, word) ||
           (family && has_series);
  });
  if (!brand.empty()) {
    words.insert(words.begin(), brand);
  }
  return _join(words);
}

std::uint64_t installed_memory(std::uint64_t kibibytes)
{
  const auto gibibytes = static_cast<double>(kibibytes) / (1024.0 * 1024.0);
  const auto step = gibibytes > 16.0 ? 8.0 : 4.0;
  return static_cast<std::uint64_t>(std::ceil(gibibytes / step) * step);
}
}

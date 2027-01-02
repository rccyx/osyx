#include "units.h"

#include <limits.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>

struct unit
{
  const char* name;
  double worth;
};

struct units
{
  const struct unit* items;
  size_t count;
};

static const struct unit TIMES[] = {{"s", 1},
                                    {"m", 60},
                                    {"h", 3600},
                                    {"d", 86400}};
static const struct unit SIZES[] = {{"MB", 1024.0 * 1024},
                                    {"GB", 1024.0 * 1024 * 1024},
                                    {"TB", 1024.0 * 1024 * 1024 * 1024}};

// a million terabytes. no disk is larger, and it still fits in 64 bits
static const double MAX_BYTES = 1024.0 * 1024 * 1024 * 1024 * 1024 * 1024;

struct quantity
{
  double number;
  const char* unit;
};

static bool read_quantity_(const char* text, struct quantity* quantity)
{
  // strtod also takes signs, spaces, "inf" and "nan"
  if (*text < '0' || *text > '9')
    return false;
  char* end;
  const double number = strtod(text, &end);
  end += strspn(end, " ");
  *quantity = (struct quantity){number, end};
  return true;
}

static bool convert_(const struct units* units, struct quantity* quantity)
{
  for (size_t i = 0; i < units->count; i++) {
    if (strcmp(quantity->unit, units->items[i].name) != 0)
      continue;
    quantity->number *= units->items[i].worth;
    return true;
  }
  return false;
}

bool read_duration(const char* text, unsigned* seconds)
{
  static const struct units UNITS = {TIMES, sizeof(TIMES) / sizeof(*TIMES)};
  struct quantity q;
  if (!read_quantity_(text, &q) || !convert_(&UNITS, &q) || q.number > UINT_MAX)
    return false;
  const unsigned whole = (unsigned)q.number;
  if (q.number > whole)
    return false;
  *seconds = whole;
  return true;
}

bool read_temperature(const char* text, unsigned* celsius)
{
  struct quantity q;
  // hotter than this is a typo, and the freezing point keeps it above zero
  if (!read_quantity_(text, &q) || q.number > 1000)
    return false;
  if (!strcmp(q.unit, "F") && q.number >= 32)
    q.number = (q.number - 32) * 5 / 9;
  else if (strcmp(q.unit, "C") != 0)
    return false;
  *celsius = (unsigned)(q.number + 0.5);
  return true;
}

bool read_percentage(const char* text, double* percent)
{
  struct quantity q;
  if (!read_quantity_(text, &q) || strcmp(q.unit, "%") != 0 || q.number > 100)
    return false;
  *percent = q.number;
  return true;
}

bool read_size(const char* text, uint64_t* bytes)
{
  static const struct units UNITS = {SIZES, sizeof(SIZES) / sizeof(*SIZES)};
  struct quantity q;
  if (!read_quantity_(text, &q) || !convert_(&UNITS, &q) ||
      q.number > MAX_BYTES)
    return false;
  *bytes = (uint64_t)q.number;
  return true;
}

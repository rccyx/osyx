#include "editor/selection.hpp"

#include "harness/check.hpp"

namespace {

using voice::Edge;
using voice::Selection;

void keeping_plays_only_the_middle()
{
  const Selection selection(10);
  const auto parts = selection.parts();
  check(parts.size() == 1);
  check(parts.front().start == selection.start());
  check(parts.front().end == selection.end());
}

void cutting_plays_only_the_sides()
{
  Selection selection(10);
  selection.set_cutting(true);
  const auto parts = selection.parts();
  check(parts.size() == 2);
  check(parts.front().end == selection.start());
  check(parts.back().start == selection.end());
}

void cutting_everything_leaves_silence()
{
  Selection selection(10);
  selection.set_cutting(true);
  selection.move(Edge::start, 0);
  selection.move(Edge::end, 10);
  check(!selection.can_cut());
  check(selection.parts().front().seconds() == 0);
}

}

int main()
{
  keeping_plays_only_the_middle();
  cutting_plays_only_the_sides();
  cutting_everything_leaves_silence();
}

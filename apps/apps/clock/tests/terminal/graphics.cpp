#include "terminal/graphics.hpp"

#include "harness/check.hpp"
#include "terminal/terminal.hpp"

#include <array>
#include <string>
#include <string_view>
#include <vector>

namespace {
using clock_app::Placement;
using clock_app::Size;
using clock_app::Texture;
using clock_app::terminal::Graphics;

constexpr Size SCREEN{.width = 800, .height = 480, .cols = 80, .rows = 24};

void upload_larger_than_a_chunk_is_split_without_padding()
{
  Graphics graphics;
  graphics.seed(42);
  const Texture texture{.id = 1,
                        .width = 10,
                        .height = 10,
                        .png = std::vector<unsigned char>(3073)};
  const std::array placements{
      Placement{.texture = texture, .x = 0, .y = 0}
  };
  const auto frame = graphics.frame(SCREEN, placements);
  const auto chunks = "\x1b_Ga=t,f=100,t=d,q=2,i=42,m=1;" +
                      std::string(4096, 'A') + "\x1b\\\x1b_Gm=0;AA==\x1b\\";
  check(frame.contains(chunks));
}

void moved_texture_is_clipped_without_another_upload()
{
  Graphics graphics;
  graphics.seed(42);
  const Texture texture{
      .id = 1,
      .width = 10,
      .height = 10,
      .png = {1, 2, 3}
  };
  const std::array first{
      Placement{.texture = texture, .x = 0, .y = 0}
  };
  const std::array moved{
      Placement{.texture = texture, .x = -2, .y = 21}
  };
  check(graphics.frame(SCREEN, first).contains("a=t"));
  const auto frame = graphics.frame(SCREEN, moved);
  check(!frame.contains("a=t"));
  check(
      frame.contains("\x1b[2;1H\x1b_Ga=p,q=2,C=1,i=42,p=1,z=1,X=0,Y=1,x=2,y=0,"
                     "w=8,h=10"));
}

void unchanged_frame_sends_no_placement()
{
  Graphics graphics;
  graphics.seed(42);
  const Texture texture{
      .id = 1,
      .width = 10,
      .height = 10,
      .png = {1, 2, 3}
  };
  const std::array placements{
      Placement{.texture = texture, .x = 0, .y = 0}
  };
  check(graphics.frame(SCREEN, placements).contains("a=p"));
  check(!graphics.frame(SCREEN, placements).contains("a=p"));
}

void hidden_texture_comes_back_without_another_upload()
{
  Graphics graphics;
  graphics.seed(42);
  const Texture texture{
      .id = 1,
      .width = 10,
      .height = 10,
      .png = {1, 2, 3}
  };
  const std::array placements{
      Placement{.texture = texture, .x = 0, .y = 0}
  };
  check(graphics.frame(SCREEN, placements).contains("a=t"));
  check(graphics.frame(SCREEN, {}).contains("a=d,d=i,q=2,i=42,p=1"));
  check(!graphics.frame(SCREEN, placements).contains("a=t"));
}

void clearing_frees_every_uploaded_texture()
{
  Graphics graphics;
  graphics.seed(42);
  const Texture texture{
      .id = 1,
      .width = 10,
      .height = 10,
      .png = {1, 2, 3}
  };
  const std::array placements{
      Placement{.texture = texture, .x = 0, .y = 0}
  };
  check(graphics.frame(SCREEN, placements).contains("a=t"));
  std::string output;
  graphics.clear(output);
  check(output == "\x1b_Ga=d,d=I,q=2,i=42;\x1b\\");
}

void support_query_stores_no_image()
{
  check(clock_app::terminal::graphics_query(42) ==
        "\x1b_Gi=42,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c");
}
}

int main()
{
  upload_larger_than_a_chunk_is_split_without_padding();
  moved_texture_is_clipped_without_another_upload();
  unchanged_frame_sends_no_placement();
  hidden_texture_comes_back_without_another_upload();
  clearing_frees_every_uploaded_texture();
  support_query_stores_no_image();
}

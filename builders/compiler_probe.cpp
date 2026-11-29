#include <algorithm>
#include <array>
#include <string>
#include <string_view>
#include <vector>

// hyprland embeds its default lua configuration at compile time.
static constexpr unsigned char embedded[] = {
#embed "embed.txt"
};

int main()
{
    // compiling and running this exercises the newer libstdc++ apis.
    constexpr std::array values{1, 2, 3};
    constexpr std::array prefix{1, 2};
    static_assert(std::ranges::starts_with(values, prefix));
    std::vector<int> output{1};
    const std::array<int, 2> input{2, 3};
    output.append_range(input);
    output.insert_range(output.end(), input);
    const std::string root{"/tmp/"};
    const std::string_view leaf{"gcc"};
    return embedded[0] == 'o' && output.size() == 5 &&
           root + leaf == "/tmp/gcc" ? 0 : 1;
}

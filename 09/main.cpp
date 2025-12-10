#include <algorithm>
#include <bitset>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <iterator>
#include <limits>
#include <numeric>
#include <sstream>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>

using coord_t = int64_t;

const char delim = ',';

struct rect
{
    coord_t x;
    coord_t y;

    rect(const std::string s)
    {
        size_t delim_idx = s.find(delim);
        this->x = std::stoull(s.substr(0, delim_idx));
        this->y = std::stoull(s.substr(delim_idx + 1, s.npos));
    }

    std::string to_str(void) const
    {
        std::ostringstream ss;
        ss << "RECT [" << x << ", " << y << "]";
        return ss.str();
    }
};

/* Part 1 *********************************************************************/

size_t
get_biggest_rect(std::vector<rect>& rects)
{
    size_t big = 0;

    std::sort(rects.begin(), rects.end(),
        [](rect& r1, rect r2) { return r1.x <= r2.x; });

    for (size_t i = 0; i < rects.size() - 1; ++i)
    {
        const rect r1 = rects.at(i);
        for (size_t j = i + 1; j < rects.size(); ++j)
        {
            const rect r2 = rects.at(j);
            size_t area = (r2.x - r1.x + 1) * (std::abs(r2.y - r1.y) + 1);
            std::cout << r1.to_str() << " * " << r2.to_str() << " = " << area
                      << std::endl;
            if (big < area)
            {
                big = area;
            }
        }
    }

    std::cout << "BIG " << big << std::endl;
    return big;
}

/* Part 2 *********************************************************************/

// size_t
// hash_combine(size_t lhs, size_t rhs)
//{
// lhs ^= rhs + 0x9e3779b9 + (lhs << 6) + (lhs >> 2);
// return lhs;
//}

// namespace std
//{
// template <typename T1, typename T2> struct hash<pair<T1, T2>>
//{
// std::size_t operator()(pair<T1, T2> const& _p) const noexcept
//{
// size_t seed = 0;
//::hash_combine(seed, _p.first);
//::hash_combine(seed, _p.second);
// return seed;
//}
//};
//}

// std::unordered_map<std::pair<coord_t, coord_t>, bool> seen;
std::unordered_map<std::string, bool> seen;

using dir_t = std::pair<int32_t, int32_t>;
const std::vector<dir_t> dirs { { -1, 0 }, { +1, 0 }, { 0, -1 }, { 0, +1 } };

std::string
coords_to_str(coord_t x, coord_t y)
{
    std::ostringstream oss;
    oss << x << "-" << y;
    return oss.str();
}

bool
is_on_line(coord_t x, coord_t y, const std::vector<rect>& rs)
{
    for (auto r_it = rs.cbegin(); r_it != rs.cend(); std::advance(r_it, 1))
    {
        const rect& r1 = *r_it;
        const rect& r2
            = std::next(r_it) == rs.cend() ? rs.front() : (*std::next(r_it));

        if (r1.x == r2.x)
        {
            if (x == r1.x
                && (y >= std::min(r1.y, r2.y) && y <= std::max(r1.y, r2.y)))
            {
                return true;
            }
        }

        if (r1.y == r2.y)
        {
            if (y == r1.y
                && (x >= std::min(r1.x, r2.x) && x <= std::max(r1.x, r2.x)))
            {
                return true;
            }
        }
    }
    return false;
}

bool
is_within_with_dir(coord_t x, coord_t y, const dir_t& dir,
    const std::vector<rect>& rs, const coord_t rs_w, const coord_t rs_h)
{
    if (const auto& cache = seen.find(coords_to_str(x, y)); cache != seen.end())
    {
        return cache->second;
    }

    if (x < 0 || x > rs_w || y < 0 || y > rs_h)
    {
        return false;
    }

    bool within;

    if (is_on_line(x, y, rs))
    {
        within = true;
    }
    else
    {
        within = is_within_with_dir(
            x + dir.first, y + dir.second, dir, rs, rs_w, rs_h);
    }

    // seen.insert(std::make_pair(std::make_pair(x, y), within));
    seen.insert(std::make_pair(coords_to_str(x, y), within));
    // std::cout << "ADD " << coords_to_str(x, y) << " -- " << within <<
    // std::endl;
    return within;
}

bool
is_within_old(coord_t x, coord_t y, const std::vector<rect>& rs, const coord_t rs_w,
    const coord_t rs_h)
{
    if (const auto& cache = seen.find(coords_to_str(x, y)); cache != seen.end())
    {
        return cache->second;
    }

    if (x < 0 || x >= rs_w || y < 0 || y >= rs_h)
    {
        return false;
    }

    bool within;

    if (is_on_line(x, y, rs))
    {
        within = true;
    }
    else
    {
        within = true;
        for (const auto& dir : dirs)
        {
            within = within
                && is_within_with_dir(
                    x + dir.first, y + dir.second, dir, rs, rs_w, rs_h);
            if (!within)
            {
                break;
            }
        }
    }

    // seen.insert(std::make_pair(std::make_pair(x, y), within));
    seen.insert(std::make_pair(coords_to_str(x, y), within));
    // std::cout << "ADD " << coords_to_str(x, y) << " -- " << within <<
    // std::endl;
    return within;
}

bool
is_within(coord_t x, coord_t y, const dir_t& d, const std::vector<rect>& rs, const coord_t rs_w,
    const coord_t rs_h)
{
    if (const auto& cache = seen.find(coords_to_str(x, y)); cache != seen.end())
    {
        return cache->second;
    }

    bool within;

    if (is_on_line(x, y, rs))
    {
        within = true;
    }
    else
    {
        coord_t chk_x = x;
        coord_t chk_y = y;
        while (true)
        {
            chk_x += d.first;
            chk_y += d.second;

            if (chk_x <= 0 || chk_y <= 0 || chk_x >= rs_w || chk_y >= rs_h)
            {
                within = false;
                break;
            }

            if (const auto& cache = seen.find(coords_to_str(x, y)); cache != seen.end())
            {
                within = cache->second;
                break;
            }

            if (is_on_line(chk_x, chk_y, rs))
            {
                within= true;
                break;
            }

        }
    }

    // seen.insert(std::make_pair(std::make_pair(x, y), within));
    seen.insert(std::make_pair(coords_to_str(x, y), within));
     std::cout << "ADD " << coords_to_str(x, y) << " -- " << within <<
     std::endl;
    return within;
}

bool
is_valid_rect(const rect& r1, const rect& r2, const std::vector<rect> rs,
    const coord_t rs_w, const coord_t rs_h)
{
    int y_sgn = r2.y - r1.y;
    y_sgn = (0 < y_sgn) - (y_sgn < 0);

    for (size_t i = 1; i <= r2.x - r1.x; ++i)
    {
        if (!is_within(r1.x + i, r1.y, std::make_pair(0, -y_sgn), rs, rs_w, rs_h))
        {
            return false;
        }

        if (!is_within(r2.x - i, r2.y, std::make_pair(0, +y_sgn), rs, rs_w, rs_h))
        {
            return false;
        }
    }

    for (size_t i = 1; i <= std::abs(r2.y - r1.y); ++i)
    {
        if (!is_within(r1.x, r1.y + y_sgn * i, std::make_pair(-1, 0), rs, rs_w, rs_h))
        {
            return false;
        }

        if (!is_within(r2.x, r2.y - y_sgn * i, std::make_pair(+1, 0), rs, rs_w, rs_h))
        {
            return false;
        }
    }
    return true;
}

size_t
get_biggest_valid_rect(
    const std::vector<rect>& rects, const coord_t rs_w, const coord_t rs_h)
{
    size_t big = 0;

    std::vector<rect> sorted_rs(rects);
    std::sort(sorted_rs.begin(), sorted_rs.end(),
        [](rect& r1, rect r2) { return r1.x <= r2.x; });

    for (size_t i = 0; i < sorted_rs.size() - 1; ++i)
    {
        const rect r1 = sorted_rs.at(i);
        for (size_t j = i + 1; j < sorted_rs.size(); ++j)
        {
            const rect r2 = sorted_rs.at(j);

            size_t area = (r2.x - r1.x + 1) * (std::abs(r2.y - r1.y) + 1);
            bool valid = is_valid_rect(r1, r2, rects, rs_w, rs_h);
             std::cout << r1.to_str() << " * " << r2.to_str() << " = " << area
            << " - VALID " << valid << std::endl;
            if (big < area && valid)
            {
                big = area;
            }
        }
    }

    std::cout << "VALID " << big << std::endl;
    return big;
}

/* Main ***********************************************************************/

void
do_one_file(std::string _path)
{
    std::vector<rect> ins;
    std::ifstream fd(_path);
    std::string buf;

    coord_t rs_width = -1;
    coord_t rs_height = -1;

    while (std::getline(fd, buf))
    {
        ins.emplace_back(buf);
        rs_width = std::max(rs_width, ins.back().x);
        rs_height = std::max(rs_height, ins.back().y);
        seen.insert(
            std::make_pair(coords_to_str(ins.back().x, ins.back().y), true));
    }

    // get_biggest_rect(ins);
    get_biggest_valid_rect(ins, rs_width, rs_height);
}

int
main()
{
    std::vector<std::string> tests = { "input1" };
    for (const auto& t : tests)
    {
        std::cout << "== TEST " << t << std::endl;
        do_one_file(t);
    }
    return 0;
}

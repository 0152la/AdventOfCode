#include <algorithm>
#include <bitset>
#include <cassert>
#include <cctype>
#include <cmath>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <iterator>
#include <list>
#include <numeric>
#include <queue>
#include <sstream>
#include <stack>
#include <stdexcept>
#include <string>
#include <unordered_map>
#include <vector>

const std::string dev_st_label = "you";
const std::string dev_ed_label = "out";
size_t dev_st;
size_t dev_ed;

std::unordered_map<size_t, std::vector<size_t>>
parse_links(const std::vector<std::string> ins)
{
    std::unordered_map<std::string, size_t> ids;
    const char delim = ':';

    size_t curr_id = 0;
    for (const auto& line : ins)
    {
        std::string dev = line.substr(0, line.find(delim));
        ids.insert({ dev, curr_id });
        curr_id += 1;
    }
    ids.insert({ dev_ed_label, curr_id });
    dev_st = ids.at(dev_st_label);
    dev_ed = curr_id;

    std::unordered_map<size_t, std::vector<size_t>> links(ids.size());
    curr_id = 0;
    for (const auto& line : ins)
    {
        const std::string dev = line.substr(0, line.find(delim));
        std::istringstream link_list(line.substr(line.find(delim) + 2));
        std::string buf;
        while (std::getline(link_list, buf, ' '))
        {
            assert(curr_id < ids.at(buf));
            links[curr_id].push_back(ids.at(buf));
        }
        curr_id += 1;
    }

    return links;
}

struct dev_path
{
    size_t next_idx;
    std::vector<bool> curr_path;
    std::vector<std::string> ptt;

    dev_path(size_t _nxt, std::vector<bool> _p) :
        next_idx(_nxt),
        curr_path(_p) { };
};

/* Part 1 *********************************************************************/

size_t
count_paths(std::vector<std::string> ins)
{
    std::unordered_map<size_t, std::vector<size_t>> links = parse_links(ins);

    std::vector<bool> path_st(links.size(), false);

    std::queue<dev_path> to_solve;
    to_solve.emplace(dev_st, path_st);
    size_t solved = 0;

    while (!to_solve.empty())
    {
        dev_path curr = to_solve.front();
        to_solve.pop();

        curr.curr_path.at(curr.next_idx) = true;
        for (size_t nxt : links.at(curr.next_idx))
        {
            if (nxt == dev_ed)
            {
                solved += 1;
                continue;
            }
            if (!curr.curr_path.at(nxt))
            {
                to_solve.emplace(nxt, curr.curr_path);
            }
        }
    }

    std::cout << "PATHS " << solved << std::endl;
    return solved;
}

/* Part 2 *********************************************************************/

const std::string p2_st_label = "svr";
const std::string p2_fft_label = "fft";
const std::string p2_dac_label = "dac";
const std::string p2_ed_label = "out";

enum MARK
{
    Perm,
    Temp,
    None,
};

struct node
{
    const std::string name;
    size_t idx;
    MARK mark;
    std::vector<node*> to;

    node(const std::string& _n) :
        name(_n),
        mark(MARK::None) { };

    auto get_mark(void) const -> const decltype(mark) { return this->mark; }

    void set_mark(MARK _m) { this->mark = _m; };

    void add_edge(node* _t) { this->to.push_back(_t); };

    auto get_succs(void) const -> decltype(this->to) { return this->to; };

    void set_idx(size_t _i) { this->idx = _i; };
};

using nodes_t = std::vector<node*>;
using nodes_sorted_t = std::list<node*>;

nodes_t
parse_nodes(const std::vector<std::string> ins)
{
    nodes_t ns;
    const char delim = ':';
    std::unordered_map<std::string, node*> by_name;

    for (const auto& line : ins)
    {
        std::string dev = line.substr(0, line.find(delim));
        ns.emplace_back(new node(dev));
        by_name.emplace(dev, ns.back());
    }
    ns.emplace_back(new node(p2_ed_label));
    by_name.emplace(p2_ed_label, ns.back());

    for (size_t i = 0; i < ins.size(); ++i)
    {
        std::istringstream link_list(ins[i].substr(ins[i].find(delim) + 2));
        std::string buf;
        while (std::getline(link_list, buf, ' '))
        {
            ns[i]->add_edge(by_name.at(buf));
        }
    }

    return ns;
}

void
visit(node* n, nodes_sorted_t& sorted, const nodes_t& ns)
{
    const MARK& p_m = n->get_mark();
    if (p_m == MARK::Perm)
    {
        return;
    }

    if (p_m == MARK::Temp)
    {
        std::cout << "CYCLE " << std::endl;
        std::exit(1);
    }

    n->set_mark(MARK::Temp);
    for (auto& nxt : n->get_succs())
    {
        visit(nxt, sorted, ns);
    }

    n->set_mark(MARK::Perm);
    sorted.push_front(n);
}

nodes_sorted_t
sort_graph(const nodes_t& ns)
{
    nodes_sorted_t sorted;

    for (auto& n : ns)
    {
        if (n->get_mark() == MARK::None)
        {
            visit(n, sorted, ns);
        }
    }

    size_t curr_idx = 0;
    for (auto& n : sorted)
    {
        n->set_idx(curr_idx);
        curr_idx += 1;
        // std::cout << n->name << " -- ";
    }
    // std::cout << std::endl;

    return sorted;
}

const node*
find_node(std::string name, const nodes_sorted_t& ns_sort)
{
    for (const auto& n : ns_sort)
    {
        if (n->name == name)
        {
            return n;
        }
    }
    assert(false);
}

size_t
count_path_from_to(
    const node* from, const node* to, const nodes_sorted_t& ns_sort)
{
    std::cout << "START " << from << " TO " << to << std::endl;
    if (from == to)
    {
        return 1;
    }
    // size_t seed = from->get_succs().size();
    size_t seed = std::count_if(ns_sort.begin(), ns_sort.end(),
        [&to, &from](const node* n) { return n->idx > from->idx && n->idx < to->idx; });
    for (const auto& s : from->get_succs())
    {
        if (s->idx < to->idx)
        {
            seed *= count_path_from_to(s, to, ns_sort);
        }
    }
    std::cout << "END " << from << " TO " << to << std::endl;

    return seed;

    // std::queue<const node*> to_solve;
    // to_solve.push(from);
    // size_t solved = 0;
    // while (!to_solve.empty())
    //{
    // const node* curr = to_solve.front();
    // to_solve.pop();
    // std::cout << "SIZE " << to_solve.size() << std::endl;
    // for (const auto nxt_n : curr->get_succs())
    //{
    // if (nxt_n == to)
    //{
    // solved += 1;
    // continue;
    //}

    // if (nxt_n->idx > to->idx || nxt_n->idx < from->idx)
    //{
    // continue;
    //}

    // to_solve.push(nxt_n);
    //}
    //}

    // std::cout << "SOLVED " << from->name << " - " << to->name
    //<< " == " << solved << std::endl;
    // return solved;
}

size_t
count_paths_valid(std::vector<std::string> ins)
{
    nodes_t ns = parse_nodes(ins);
    nodes_sorted_t ns_sort = sort_graph(ns);

    size_t valid = 1;
    const std::vector<std::pair<std::string, std::string>> lbls
        = { { p2_st_label, p2_fft_label },
              { p2_fft_label, p2_dac_label },
              { p2_dac_label, p2_ed_label },
          };

    for (const auto& [f, t] : lbls)
    {
        size_t solved = count_path_from_to(
            find_node(f, ns_sort), find_node(t, ns_sort), ns_sort);
        valid *= solved;
        std::cout << "SOLVED " << f << " - " << t << " == " << solved
                  << std::endl;
    }

    std::cout << "VALID " << valid << std::endl;
    return valid;
}

/* Main ***********************************************************************/

void
do_one_file(std::string _path)
{
    std::vector<std::string> ins;
    std::ifstream fd(_path);
    std::string buf;

    while (std::getline(fd, buf))
    {
        ins.emplace_back(buf);
    }

    count_paths_valid(ins);
}

int
main()
{
    std::vector<std::string> tests = { "input2" };
    for (const auto& t : tests)
    {
        std::cout << "== TEST " << t << std::endl;
        do_one_file(t);
    }
    return 0;
}

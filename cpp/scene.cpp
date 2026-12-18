
#include "scene.hpp"

#include <algorithm>
#include <iostream>
#include <utility>

Node::Node(std::string new_name, Rect new_rect)
    : name(std::move(new_name)), rect(new_rect) {}

Node::~Node() { std::cout << "DROP " << name << '\n'; }

Editor::Editor() : root_(std::make_shared<Node>("root", Rect{0, 0, 0, 0})) {}

NodeRef Editor::find_in_subtree(const NodeRef& node, const std::string& name) {
    if (!node) return nullptr;
    if (node->name == name) return node;
    for (const auto& child : node->children) {
        if (auto found = find_in_subtree(child, name)) return found;
    }
    return nullptr;
}

NodeRef Editor::find_in_scene(const std::string& name) const {
    return find_in_subtree(root_, name);
}

NodeRef Editor::find_in_clipboard(const std::string& name) const {
    return find_in_subtree(clipboard_, name);
}

NodeRef Editor::parent_of(const NodeRef& node) {
    return node ? node->parent.lock() : nullptr;
}

void Editor::attach(const NodeRef& parent, const NodeRef& child) {
    child->parent = parent;                // weak reference; no cycle
    parent->children.push_back(child);    // strong reference
}

void Editor::print_tree(std::ostream& out) const {
    auto visit = [&](auto&& self, const NodeRef& node, int depth) -> void {
        out << std::string(static_cast<size_t>(depth) * 2, ' ')
            << node->name << " (" << node->rect.x << ',' << node->rect.y
            << " " << node->rect.width << 'x' << node->rect.height << ")\n";
        for (const auto& child : node->children) self(self, child, depth + 1);
    };
    visit(visit, root_, 0);
}

// --------------------- STUDENT IMPLEMENTATIONS -----------------------

bool Editor::add(const std::string& parent, const std::string& name, Rect rect) {
    if (rect.width <= 0 || rect.height <= 0) return false;
    if (find_in_scene(name) || find_in_clipboard(name)) return false;

    auto parent_node = find_in_scene(parent);
    if (!parent_node) return false;

    auto child = std::make_shared<Node>(name, rect);
    attach(parent_node, child);
    return true;
}

bool Editor::move_node(const std::string& name, int dx, int dy) {
    auto node = find_in_scene(name);
    if (!node || node == root_) return false;

    node->rect.x += dx;
    node->rect.y += dy;
    return true;
}

Point Editor::world_position_of(const NodeRef& node) {
    Point position{};
    auto current = node;
    while (current) {
        position.x += current->rect.x;
        position.y += current->rect.y;
        current = parent_of(current);
    }
    return position;
}

std::optional<Point> Editor::world_position(const std::string& name) const {
    auto node = find_in_scene(name);
    if (!node) return std::nullopt;
    return world_position_of(node);
}

bool Editor::overlaps(const Node& a, Point wa, const Node& b, Point wb) {
    return a.rect.width > 0 && a.rect.height > 0 &&
           b.rect.width > 0 && b.rect.height > 0 &&
           wa.x < wb.x + b.rect.width &&
           wb.x < wa.x + a.rect.width &&
           wa.y < wb.y + b.rect.height &&
           wb.y < wa.y + a.rect.height;
}

std::optional<bool> Editor::intersects(const std::string& a, const std::string& b) const {
    auto left = find_in_scene(a);
    auto right = find_in_scene(b);
    if (!left || !right) return std::nullopt;

    auto wa = world_position_of(left);
    auto wb = world_position_of(right);
    return overlaps(*left, wa, *right, wb);
}

void Editor::swap_local(Node& a, Node& b) {
    std::swap(a.rect.x, b.rect.x);
    std::swap(a.rect.y, b.rect.y);
}

bool Editor::swap_positions(const std::string& a, const std::string& b) {
    auto left = find_in_scene(a);
    auto right = find_in_scene(b);
    if (!left || !right || left == right || left == root_ || right == root_) {
        return false;
    }

    swap_local(*left, *right);
    return true;
}

bool Editor::detach_from_parent(const NodeRef& node) {
    auto parent = parent_of(node);
    if (!parent) return false;

    auto& siblings = parent->children;
    auto it = std::find(siblings.begin(), siblings.end(), node);
    if (it == siblings.end()) return false;

    siblings.erase(it);
    node->parent.reset();
    return true;
}

bool Editor::erase(const std::string& name) {
    auto node = find_in_scene(name);
    if (!node || node == root_) return false;
    return detach_from_parent(node);
}

NodeRef Editor::selected_node() const {
    return selected_ ? selected_->lock() : nullptr;
}

bool Editor::select(const std::string& name) {
    auto node = find_in_scene(name);
    if (!node) return false;
    selected_ = NodeWeak(node);
    return true;
}

std::string Editor::info() const {
    if (!selected_) return "NO_SELECTION";
    auto node = selected_node();
    if (!node) return "EXPIRED";
    return "SELECTED " + node->name;
}

bool Editor::delete_selected() {
    auto node = selected_node();
    if (!node || node == root_) return false;
    if (!detach_from_parent(node)) return false;

    // The promoted selection owns the detached node through this statement.
    std::cout << "AFTER_DETACH " << node->name << '\n';
    return true;
}

bool Editor::cut() {
    auto node = selected_node();
    if (!node || node == root_) return false;
    if (!detach_from_parent(node)) return false;

    clipboard_ = node;
    return true;
}

bool Editor::paste(const std::string& new_parent) {
    if (!clipboard_) return false;
    auto parent = find_in_scene(new_parent);
    if (!parent) return false;

    attach(parent, clipboard_);
    clipboard_.reset();
    return true;
}

void Editor::unselect() { selected_.reset(); }

void Editor::clear_clipboard() { clipboard_.reset(); }

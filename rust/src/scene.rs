use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub type NodeRef = Rc<RefCell<Node>>;
pub type NodeWeak = Weak<RefCell<Node>>;

pub struct Node {
    pub name: String,
    pub rect: Rect,
    pub parent: Option<NodeWeak>, // Scaffold: a child does NOT own its parent.
    pub children: Vec<NodeRef>,   // Parents own their children.
}

impl Node {
    pub fn new(name: &str, rect: Rect) -> NodeRef {
        Rc::new(RefCell::new(Node {
            name: name.to_string(),
            rect,
            parent: None,
            children: Vec::new(),
        }))
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("DROP {}", self.name);
    }
}

pub struct Editor {
    root: NodeRef,

    // selection is weak, but the clipboard still owns its node.
    selected: Option<NodeWeak>,
    clipboard: Option<NodeRef>,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            root: Node::new("root", Rect { x: 0, y: 0, width: 0, height: 0 }),
            selected: None,
            clipboard: None,
        }
    }

    // ---------------------- SUPPLIED HELPERS ----------------------

    fn find_in_subtree(node: &NodeRef, name: &str) -> Option<NodeRef> {
        let borrowed = node.borrow();
        if borrowed.name == name {
            return Some(Rc::clone(node));
        }
        for child in &borrowed.children {
            if let Some(found) = Self::find_in_subtree(child, name) {
                return Some(found);
            }
        }
        None
    }

    fn find_in_scene(&self, name: &str) -> Option<NodeRef> {
        Self::find_in_subtree(&self.root, name)
    }

    fn find_in_clipboard(&self, name: &str) -> Option<NodeRef> {
        self.clipboard.as_ref().and_then(|c| Self::find_in_subtree(c, name))
    }

    fn parent_of(node: &NodeRef) -> Option<NodeRef> {
        node.borrow().parent.as_ref().and_then(Weak::upgrade)
    }

    fn attach(parent: &NodeRef, child: &NodeRef) {
        child.borrow_mut().parent = Some(Rc::downgrade(parent));
        parent.borrow_mut().children.push(Rc::clone(child));
    }

    pub fn print_tree(&self) {
        fn visit(node: &NodeRef, depth: usize) {
            let borrowed = node.borrow();
            println!(
                "{}{} ({},{} {}x{})",
                "  ".repeat(depth),
                borrowed.name,
                borrowed.rect.x,
                borrowed.rect.y,
                borrowed.rect.width,
                borrowed.rect.height
            );
            for child in &borrowed.children {
                visit(child, depth + 1);
            }
        }
        visit(&self.root, 0);
    }

    // ------------------- STUDENT IMPLEMENTATIONS ------------------

    pub fn add(&mut self, parent: &str, name: &str, rect: Rect) -> bool {
        if rect.width <= 0 || rect.height <= 0 {
            return false;
        }
        if self.find_in_scene(name).is_some() || self.find_in_clipboard(name).is_some() {
            return false;
        }

        let Some(parent_node) = self.find_in_scene(parent) else {
            return false;
        };
        let child = Node::new(name, rect);
        Self::attach(&parent_node, &child);
        true
    }

    pub fn move_node(&mut self, name: &str, dx: i32, dy: i32) -> bool {
        let Some(node) = self.find_in_scene(name) else {
            return false;
        };
        if Rc::ptr_eq(&node, &self.root) {
            return false;
        }

        let mut borrowed = node.borrow_mut();
        borrowed.rect.x += dx;
        borrowed.rect.y += dy;
        true
    }

    fn world_position_of(node: &NodeRef) -> Point {
        let mut position = Point { x: 0, y: 0 };
        let mut current = Some(Rc::clone(node));
        while let Some(n) = current {
            {
                let borrowed = n.borrow();
                position.x += borrowed.rect.x;
                position.y += borrowed.rect.y;
            }
            current = Self::parent_of(&n);
        }
        position
    }

    pub fn world_position(&self, name: &str) -> Option<Point> {
        let node = self.find_in_scene(name)?;
        Some(Self::world_position_of(&node))
    }

    fn overlaps(a: &Node, wa: Point, b: &Node, wb: Point) -> bool {
        a.rect.width > 0 && a.rect.height > 0 &&
        b.rect.width > 0 && b.rect.height > 0 &&
        wa.x < wb.x + b.rect.width &&
        wb.x < wa.x + a.rect.width &&
        wa.y < wb.y + b.rect.height &&
        wb.y < wa.y + a.rect.height
    }

    pub fn intersects(&self, a: &str, b: &str) -> Option<bool> {
        let left = self.find_in_scene(a)?;
        let right = self.find_in_scene(b)?;
        let wa = Self::world_position_of(&left);
        let wb = Self::world_position_of(&right);
        let left_node = left.borrow();
        let right_node = right.borrow();
        Some(Self::overlaps(&left_node, wa, &right_node, wb))
    }

    fn swap_local(a: &mut Node, b: &mut Node) {
        std::mem::swap(&mut a.rect.x, &mut b.rect.x);
        std::mem::swap(&mut a.rect.y, &mut b.rect.y);
    }

    pub fn swap_positions(&mut self, a: &str, b: &str) -> bool {
        let Some(left) = self.find_in_scene(a) else {
            return false;
        };
        let Some(right) = self.find_in_scene(b) else {
            return false;
        };
        if Rc::ptr_eq(&left, &right) ||
           Rc::ptr_eq(&left, &self.root) ||
           Rc::ptr_eq(&right, &self.root) {
            return false;
        }

        // The identity check ensures these are two distinct RefCells.
        let mut first = left.borrow_mut();
        let mut second = right.borrow_mut();
        Self::swap_local(&mut first, &mut second);
        true
    }

    fn detach_from_parent(node: &NodeRef) -> bool {
        let Some(parent) = Self::parent_of(node) else {
            return false;
        };
        // End the shared borrow before taking the mutable borrow below.
        let index = {
            let borrowed = parent.borrow();
            borrowed.children.iter().position(|child| Rc::ptr_eq(child, node))
        };
        let Some(index) = index else {
            return false;
        };

        parent.borrow_mut().children.remove(index);
        node.borrow_mut().parent = None;
        true
    }

    pub fn erase(&mut self, name: &str) -> bool {
        let Some(node) = self.find_in_scene(name) else {
            return false;
        };
        if Rc::ptr_eq(&node, &self.root) {
            return false;
        }
        Self::detach_from_parent(&node)
    }

    fn selected_node(&self) -> Option<NodeRef> {
        self.selected.as_ref().and_then(Weak::upgrade)
    }

    pub fn select(&mut self, name: &str) -> bool {
        let Some(node) = self.find_in_scene(name) else {
            return false;
        };
        self.selected = Some(Rc::downgrade(&node));
        true
    }

    pub fn info(&self) -> String {
        if self.selected.is_none() {
            return "NO_SELECTION".to_string();
        }
        match self.selected_node() {
            Some(node) => format!("SELECTED {}", node.borrow().name),
            None => "EXPIRED".to_string(),
        }
    }

    pub fn delete_selected(&mut self) -> bool {
        let Some(node) = self.selected_node() else {
            return false;
        };
        if Rc::ptr_eq(&node, &self.root) || !Self::detach_from_parent(&node) {
            return false;
        }
        println!("AFTER_DETACH {}", node.borrow().name);
        true
    }

    pub fn cut(&mut self) -> bool {
        let Some(node) = self.selected_node() else {
            return false;
        };
        if Rc::ptr_eq(&node, &self.root) || !Self::detach_from_parent(&node) {
            return false;
        }
        self.clipboard = Some(node);
        true
    }

    pub fn paste(&mut self, new_parent: &str) -> bool {
        let Some(clipboard) = self.clipboard.as_ref() else {
            return false;
        };
        let Some(parent) = self.find_in_scene(new_parent) else {
            return false;
        };
        Self::attach(&parent, clipboard);
        self.clipboard = None;
        true
    }

    pub fn unselect(&mut self) {
        self.selected = None;
    }

    pub fn clear_clipboard(&mut self) {
        self.clipboard = None;
    }
}

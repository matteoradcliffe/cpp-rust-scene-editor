# C++ and Rust Scene Editor

Two command-line implementations of a 2D scene graph. Both editors use the same text commands to edit a hierarchy of rectangles and make object lifetimes visible through `DROP` messages. The editor works with coordinates and hierarchy in memory.

## Ownership model

A root owns the attached tree. Each parent owns its children, and each child can navigate back to its parent through a weak reference. The editor finds nodes by name and computes world coordinates by summing the local coordinates along the parent chain.

| Operation | C++17 | Rust |
| --- | --- | --- |
| Parent owns children | `std::shared_ptr<Node>` | `Rc<RefCell<Node>>` |
| Child links to parent | `std::weak_ptr<Node>` | `Weak<RefCell<Node>>` |
| Use the selection | `lock()` creates a temporary strong reference | `upgrade()` creates a temporary strong reference |
| Mutate two nodes in `swap` | Pass two distinct `Node&` references | Check identity with `Rc::ptr_eq`, then borrow each `RefCell` mutably |
| Keep a cut subtree alive | Clipboard holds a `shared_ptr` | Clipboard holds an `Rc` |

The weak parent links avoid reference cycles. In both versions, detaching a node releases the parent's ownership. A temporary strong reference keeps a detached node alive long enough for `delete-selected` to print `AFTER_DETACH`. In Rust, `Rc` tracks lifetime and `RefCell` checks shared and exclusive borrows at runtime. The self-swap guard avoids attempting two mutable borrows of the same node.

An earlier coursework milestone used strong selection, which could keep an erased node alive until it was unselected. The archived final implementation uses weak selection in both languages.

## Build and run

Use a C++17 compiler and GNU Make for C++, and a current stable Rust toolchain with Cargo for Rust. Both implementations use their standard libraries.

```sh
make -C cpp
./cpp/scene_editor

cargo run --locked --manifest-path rust/Cargo.toml
```

Enter these commands in either editor:

```text
add root card 10 20 4 5
add card icon 2 3 1 1
worldpos icon
select icon
cut
info
clear-clipboard
info
quit
```

`worldpos icon` prints `WORLD 12 23`. After `cut`, `info` prints `SELECTED icon` because the clipboard owns the detached node. Clearing the clipboard prints `DROP icon`, and the next `info` reports `EXPIRED`. Use `help` for commands including `move`, `intersects`, `swap`, `erase`, and `paste`. Both editors also accept command files through standard input.

## Validation and tradeoffs

Built on Debian Linux with GCC 14 and Rust 1.85.1. Both implementations produced identical output for four archived command sequences. The example above was also checked against its expected coordinates, selection state, and destruction messages.

Both editors are single-threaded. Tree search is recursive and looks through the hierarchy by name. The final versions agree on the tested ownership scenarios. Their error handling differs for some malformed numeric inputs because C++ uses `std::stoi` and Rust parses the whole token as an `i32`.

## Coursework and attribution

Completed for CSCI 312 at William & Mary. The course supplied the CLI, node types, traversal and output scaffolding, and the core ownership structure. The coursework implementation filled in the editor operations and moved selection from strong to weak ownership. The assignment allowed AI assistance.

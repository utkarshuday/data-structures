use std::mem;

pub struct List {
    head: Link,
}

struct Node {
    element: i32,
    next: Link,
}

enum Link {
    More(Box<Node>),
    Empty,
}

impl List {
    pub fn new() -> Self {
        Self { head: Link::Empty }
    }

    pub fn push(&mut self, element: i32) {
        let new_node = Box::new(Node {
            element,
            next: mem::replace(&mut self.head, Link::Empty),
        });

        self.head = Link::More(new_node);
    }

    pub fn pop(&mut self) -> Option<i32> {
        match mem::replace(&mut self.head, Link::Empty) {
            Link::More(node) => {
                self.head = node.next;
                Some(node.element)
            }
            Link::Empty => None,
        }
    }
}

impl Default for List {
    fn default() -> Self {
        Self { head: Link::Empty }
    }
}

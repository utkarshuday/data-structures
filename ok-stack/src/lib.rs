#[derive(Default)]
pub struct List<T> {
    head: Option<Box<Node<T>>>,
}

struct Node<T> {
    element: T,
    next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push(&mut self, element: T) {
        let new_node = Box::new(Node {
            element,
            next: self.head.take(),
        });

        self.head = Some(new_node);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.element
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.element)
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.head.as_mut().map(|node| &mut node.element)
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        let mut current_link = self.head.take();
        while let Some(_node) = current_link {
            current_link = self.head.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::List;

    #[test]
    fn list_allows_push_and_pop() {
        let mut list = List::new();

        // Check empty list behaves right
        assert_eq!(list.pop(), None);

        // Populate list
        list.push(1);
        list.push(2);
        list.push(3);

        // Check normal removal
        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));

        // Push some more just to make sure nothing's corrupted
        list.push(4);
        list.push(5);

        // Check normal removal
        assert_eq!(list.pop(), Some(5));
        assert_eq!(list.pop(), Some(4));

        // Check exhaustion
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.pop(), None);
    }

    #[test]
    fn peek() {
        let mut list = List::new();
        assert_eq!(list.peek(), None);
        assert_eq!(list.peek_mut(), None);
        list.push(1);
        list.push(2);
        list.push(3);

        assert_eq!(list.peek(), Some(&3));
        assert_eq!(list.peek_mut(), Some(&mut 3));
    }

    // fn list_allows_push_and_pop_string() {
    //     let mut list = List::<String>::new();
    //
    //     // Check empty list behaves right
    //     assert_eq!(list.pop(), None);
    //
    //     // Populate list
    //     list.push(String::from("Utkarsh"));
    //     list.push(String::from("Uday"));
    //     list.push(String::from("Ganesh"));
    //
    //     // Check normal removal
    //     // assert_eq!(list.pop(), Some("Ganesh"));
    //     // assert_eq!(list.pop(), Some(2));
    //     //
    //     // // Push some more just to make sure nothing's corrupted
    //     // list.push(4);
    //     // list.push(5);
    //     //
    //     // // Check normal removal
    //     // assert_eq!(list.pop(), Some(5));
    //     // assert_eq!(list.pop(), Some(4));
    //     //
    //     // // Check exhaustion
    //     // assert_eq!(list.pop(), Some(1));
    //     // assert_eq!(list.pop(), None);
    // }
}

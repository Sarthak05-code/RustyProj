// 702677 -> ignore this number for now

const MAX: usize = 5;

struct Stack {
    data: [i32; MAX],
    top: usize,
}

impl Stack {
    fn new() -> Self {
        Self {
            data: [0; MAX],
            top: 0,
        }
    }

    fn push(&mut self, value: i32) {
        if self.top == MAX {
            println!("Stack is full.");
            return;
        }

        self.data[self.top] = value;
        self.top += 1;

        println!("Pushed {} into stack.", value);
    }

    fn pop(&mut self) -> Option<i32> {
        if self.top == 0 {
            println!("Stack is empty.");
            return None;
        }

        self.top -= 1;

        let value = self.data[self.top];

        println!("Popped {}.", value);

        Some(value)
    }

    fn peek(&self) -> Option<i32> {
        if self.top == 0 {
            return None;
        }

        Some(self.data[self.top - 1])
    }

    fn traverse(&self) {
        if self.top == 0 {
            println!("Stack is empty.");
            return;
        }

        println!("Stack: {:?}", &self.data[..self.top]);
    }
}

fn main() {
    let mut stack = Stack::new();

    stack.push(12);
    stack.push(121);
    stack.push(101);

    stack.traverse();

    stack.pop();

    stack.traverse();

    match stack.peek() {
        Some(value) => println!("Top element: {}", value),
        None => println!("Stack is empty."),
    }
}

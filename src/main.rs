use std::fmt::Display;


// 702677
fn print_message<T: Display>(message: T) {
    println!("{message}",);
}

fn main() {
    print_message(12);
    print_message("Hello , world");
    print_message(12.56);
}

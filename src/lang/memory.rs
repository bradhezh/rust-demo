use std::io;

mod lifetime;
mod ownership;

pub fn run() {
  println!("1. Ownership and Borrowing");
  println!("2. Borrow Checking and Lifetimes");

  let mut i = String::new();
  io::stdin().read_line(&mut i).expect("Failed to read line");
  let Ok(i) = i.trim().parse() as Result<u32, _> else {
    return;
  };
  match i {
    1 => ownership::run(),
    2 => lifetime::run(),
    _ => return,
  }
}

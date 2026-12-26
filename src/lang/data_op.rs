use std::io;

mod closure;
mod collection;
mod error;
mod smart_pointer;
mod structs;
mod traits;

pub fn run() {
  println!("1. Structs and Enums");
  println!("2. Traits");
  println!("3. Smart Pointers");
  println!("4. Error Handling");
  println!("5. Collections and Iterators");
  println!("6. Closures");

  let mut i = String::new();
  io::stdin().read_line(&mut i).expect("Failed to read line");
  let Ok(i) = i.trim().parse() as Result<u32, _> else {
    return;
  };
  match i {
    1 => structs::run(),
    2 => traits::run(),
    3 => smart_pointer::run(),
    /*
    4 => error::run(""),
    */
    4 => error::run("username"),
    5 => collection::run(),
    6 => closure::run(),
    _ => return,
  }
}

pub fn run() {
  trait_ptr();
  data_box();
}

trait Speak {
  fn speak(&self);
}

struct Dog;

impl Speak for Dog {
  fn speak(&self) {
    println!("Woof!");
  }
}

struct Cat;

impl Speak for Cat {
  fn speak(&self) {
    println!("Meow!");
  }
}

fn converse(o: &dyn Speak) {
  o.speak();
}

fn trait_ptr() {
  let dog = Dog;
  let cat = Box::new(Cat);

  // &Dog -> &dyn Speak
  //Woof!
  converse(&dog);
  /* Error: the trait bound `Box<Cat>: Speak` is not satisfied
  converse(&cat);
  // Box<Cat> -> Box<dyn Speak + 'static> (here `+ 'static` means even if concrete objects contain
  // references, those references must outlive 'static)
  let speak: Box<dyn Speak> = cat;
  // Error: the trait bound `Box<dyn Speak>: Speak` is not satisfied
  converse(&speak);
  */
  // Box<Cat>::as_ref() -> &Cat -> &dyn Speak
  //Meow!
  converse(cat.as_ref());
  // &*Box<Cat> -> &Cat -> &dyn Speak
  //Meow!
  converse(&*cat);
}

fn data_box() {
  let s = String::from("hello");
  //Type: Box<String>
  let mut b = Box::new(s);
  /*
  //Type: Box<str>
  let b = s.into_boxed_str();
  */
  /* String has push_str but str not */
  b.push_str(", world");
  // Box<String>: hello, world
  // Box<str>: hello
  println!("{b}");
}

use std::ops::Index;

pub fn run() {
  dynamic();
  index();
  lifetime();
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

fn dynamic() {
  let dog = Dog;
  let cat = Box::new(Cat);

  // &Dog -> &dyn Speak
  //Woof!
  converse(&dog);
  /* Error: the trait bound `Box<Cat>: Speak` is not satisfied
  converse(&cat);
  // Box<Cat> -> Box<dyn Speak + 'static>
  let speak: Box<dyn Speak> = cat;
  // Error: the trait bound `Box<dyn Speak>: Speak` is not satisfied
  converse(&speak);
  */
  // &*Box<Cat> -> &Cat -> &dyn Speak
  //Meow!
  converse(&*cat);
  // Box<Cat>::as_ref() -> &Cat -> &dyn Speak
  //Meow!
  converse(cat.as_ref());
}

struct W(String);

impl Index<usize> for W {
  type Output = str;

  fn index(&self, idx: usize) -> &Self::Output {
    &self.0[idx..idx + 1]
  }
}

fn byte<T: Index<usize, Output = str>>(w: &T, i: usize) -> &str {
  &w[i]
}

fn index() {
  let w = W(String::from("hello"));
  //h, e
  println!("{}, {}", byte(&w, 0), byte(&w, 1));
}

trait Trim<'a>: Sized {
  fn trim(input: &'a str) -> &'a str;
}

// Implement Trim<'1>, Trim<'2>, etc. for String
impl<'a> Trim<'a> for String {
  fn trim(input: &'a str) -> &'a str {
    input.trim()
  }
}

// Implement Trim<'1> for `&'1 str`, Trim<'2> for `&'2 str`, etc.
impl<'a> Trim<'a> for &'a str {
  fn trim(input: &'a str) -> &'a str {
    input.trim()
  }
}

// No outer lifetime specifier for Trim<'a> to tie 'a to, for<'a> used to require the implementation
// to work for any possible 'a
fn foo<T: for<'a> Trim<'a>>() {
  let s = String::from("  hello  ");
  println!("{}, {}", T::trim(&s), T::trim("  world  "));
}

fn lifetime() {
  // String implements Trim<'a> for any possible 'a.
  //hello, world
  foo::<String>();
  /* `&'a str` needs to tie 'a to an outer lifetime specifier and works only for that lifetime.
   * Error: implementation of Trim is not general enough
   * Trim<'0> would have to be implemented for the type &str, for any lifetime '0
   * but Trim<'1> is actually implemented for the type &'1 str, for some specific lifetime '1
  foo::<&str>();
  */
}

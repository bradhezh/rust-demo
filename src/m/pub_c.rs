use super::pri_c;

#[cfg(test)]
mod tests;

pub fn foo() {
  println!("Public items under a private ceiling are accessible in its parent tree.");
  pri_c::bar();
}

pub fn add(x: i32, y: i32) -> i32 {
  x + y
}

/*
#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn one_add_two() {
    let result = add(1, 2);
    assert_eq!(result, 3);
  }
}
*/

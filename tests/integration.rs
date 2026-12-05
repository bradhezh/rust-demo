use rust_demo::m::pub_c::*;

mod common;

#[test]
fn one_add_two() {
  common::setup();
  let result = add(1, 2);
  assert_eq!(result, 3);
}

use super::*;

// By default, tests fail if panicking or returning errors, whereas #[should_panic] makes the test
// succeed for panics, and assert!(result.is_err()) can be used to assert errors. #[ignore] ignores
// the test by default.
#[test]
fn one_add_two() {
  let result = add(1, 2);
  assert_eq!(result, 3);
}

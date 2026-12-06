use super::*;

#[test]
fn it_search() {
  assert_eq!(
    vec!["safe, fast, productive."],
    search(
      "duct",
      "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.",
      true,
    )
  );
}

#[test]
fn it_search_case_insensitive() {
  assert_eq!(
    vec!["Rust:", "Trust me."],
    search(
      "rUsT",
      "\
Rust:
safe, fast, productive.
Pick three.
Trust me.",
      false,
    )
  );
}

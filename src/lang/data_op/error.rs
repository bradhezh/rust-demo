/*
use std::error::Error;
use std::fmt::{self, Display, Formatter};
*/
use std::fs::File;
use std::io::{self, Read};

use anyhow::{self, Context, bail};
use thiserror::Error;

pub fn run(file: &str) {
  debug_assert!(!file.trim().is_empty());

  /* Equivalent to
  let user = match user(file) {
    Ok(s) => s,
    Err(e) => panic!("{e:?}"),
  };
  */
  /* Or
  let user = user(file).unwrap();
  let user = user(file).expect("Failed to get the user");
  */
  let user = user_anyhow(file).unwrap();
  println!("{user}");

  let Some(user) = user_no_err(file) else {
    return;
  };
  println!("{user}");
}

fn user_anyhow(file: &str) -> anyhow::Result<String> {
  let user = user(file).with_context(|| format!("Failed to get the user from file '{file}'"))?;
  if user.starts_with(|c: char| c.is_ascii_digit()) {
    bail!("Username shouldn't start with digits: {user}");
  }
  anyhow::Ok(user)
}

/*
enum Result<T, E> {
  Ok(T),
  Err(E),
}
*/

/*
#[derive(Debug)]
enum UserError {
  Io(io::Error),
  Invalid(String),
}

impl Display for UserError {
  fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    match self {
      UserError::Io(_) => write!(f, "I/O Error"),
      UserError::Invalid(s) => write!(f, "Invalid user: {s}"),
    }
  }
}

impl Error for UserError {
  // Chain the underlying error
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      UserError::Io(e) => Some(e),
      UserError::Invalid(_) => None,
    }
  }
}

impl From<io::Error> for UserError {
  fn from(value: io::Error) -> Self {
    UserError::Io(value)
  }
}
*/

#[derive(Debug, Error)]
enum UserError {
  #[error("I/O Error")]
  // #[from] for both Error::source and From::from
  Io(#[from] io::Error),

  #[error("Invalid user: {0}")]
  Invalid(String),
}

fn user(file: &str) -> Result<String, UserError> {
  /* Equivalent to
  let mut file = match File::open(file) {
    Ok(f) => f,
    Err(e) => return Err(UserError::Io(e)),
  };
  let mut user = String::new();
  match file.read_to_string(&mut user) {
    Err(e) => return Err(UserError::Io(e)),
    _ => (),
  };
  */
  let mut user = String::new();
  File::open(file)?.read_to_string(&mut user)?;

  /* In place
  let trimmed = user.trim();
  let start = trimmed.as_ptr() as usize - user.as_ptr() as usize;
  user.truncate(start + trimmed.len());
  user.drain(..start);
  */
  let user = user.trim().to_owned();
  if user.is_empty() {
    return Err(UserError::Invalid(user));
  }
  Ok(user)
}

fn user_no_err(file: &str) -> Option<String> {
  user(file).ok()
}

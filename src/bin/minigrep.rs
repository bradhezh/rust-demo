use std::{env, fs};

use anyhow::*;

use rust_demo::minigrep;

fn main() -> Result<()> {
  let args: Vec<_> = env::args().collect();
  let conf = Conf::build(args)?;
  run(conf)?;
  Ok(())
}

struct Conf {
  query: String,
  file: String,
  case_sensitive: bool,
}

impl Conf {
  fn build(args: Vec<String>) -> Result<Conf> {
    let mut i = 0;
    let mut query = None;
    let mut file = None;
    for s in args {
      match i {
        1 => query = Some(s),
        2 => file = Some(s),
        _ => (),
      }
      i += 1;
      if i > 2 {
        break;
      }
    }
    let query = query.ok_or(anyhow!("No query string specified"))?;
    let file = file.ok_or(anyhow!("No file path specified"))?;
    let case_sensitive = env::var("IGNORE_CASE").is_err();
    Ok(Conf {
      query,
      file,
      case_sensitive,
    })
  }
}

fn run(conf: Conf) -> Result<()> {
  let text = fs::read_to_string(&conf.file)
    .with_context(|| format!("Failed to read file '{}'", conf.file))?;
  for s in minigrep::search(&conf.query, &text, conf.case_sensitive) {
    println!("{s}");
  }
  Ok(())
}

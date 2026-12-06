#[cfg(test)]
mod tests;

pub fn search<'a>(query: &str, text: &'a str, case_sensitive: bool) -> Vec<&'a str> {
  let mut results = Vec::new();
  for line in text.lines() {
    if case_sensitive {
      if line.contains(query) {
        results.push(line);
      }
    } else {
      if line.to_lowercase().contains(&query.to_lowercase()) {
        results.push(line);
      }
    }
  }
  results
}

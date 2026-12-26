use std::{thread, time::Duration};

pub fn run() {
  closure();
  run_async();
  lifetime();
}

fn closure() {
  /* x: String */
  let x = String::from("hello");
  /* x: i32
  let x = 5;
  */
  /* `x: String`: Moved
   *  Capture by value: `f` with String follows move semantics.
   *  Type: impl FnOnce()
   * `x: i32`: Read
   *  Capture by reference: `f` with an immutable reference follows copy semantics.
   *  Type: impl Fn() */
  let f = || drop(x);
  /* Capture by value (`x: i32`: `f` with i32 still follows copy semantics)
  let f = move || drop(x);
  */
  // `x: String`: 24
  // `x: i32`
  //  Capture by reference: 8
  //  Capture by value: 4
  println!("{}", size_of_val(&f));
  /* `x: String`: Moved, Error
  // `x: i32`: 5
  println!("{x}");
  */
  /* `x: String`: Move `f`
  // `x: i32`: Copy `f`
  let _f = f;
  */
  // `x: String`: Error if `f` moved
  f();

  let s = String::from("hello");
  // Read, `f` implements `Fn`.
  //Type: impl Fn()
  /* Capture by reference: `f` with an immutable reference follows copy semantics. */
  let f = || println!("{s}");
  /* Capture by value: `f` with String follows move semantics.
  let f = move || println!("{s}");
  */
  // Capture by reference: hello
  /* Capture by value: Moved, Error */
  println!("{s}");
  // Capture by reference: Copy `f`
  /* Capture by value: Move `f` */
  let _f = f;
  // Capture by value: Error if `f` moved
  //hello
  f();
}

fn run_async() {
  let mut i = 5;
  /* To capture a reference itself by value
  let r = &mut i;
  */
  let mut f = move || {
    /* `i` is captured by value, no reference to the stack. */
    i += 1;
    println!("Closure: {i}");
    /* Although `r` itself is captured by value, it still references `i` on the stack.
    *r += 1;
    println!("Closure: {r}");
    */
  };
  // Run sync
  //Closure: 6
  f();
  // Run async
  // Capture `i`: Closure: 7
  /* Capture `r`: 'static unsatisfied, Error */
  thread::spawn(f);
  thread::sleep(Duration::from_millis(5));
  // Capture `i`: Main: 5
  // Capture `r`: Main: 6
  println!("Main: {i}");
}

/* Auto-inferred as `fn foo<F: for<'a> Fn(&'a i32) -> &'a i32>(f: F)` */
fn foo<F: Fn(&i32) -> &i32>(f: F) {
  /* No implicit for<'a> for explicit lifetime params
  fn foo<F: for<'a, 'b> Fn(&'a i32, &'b i32) -> &'a i32>(f: F) {
  */
  let x = 5;
  println!("{}", f(&x));
  /* For explicit lifetime params and for<'a>
  let y = 0;
  println!("{}", f(&x, &y));
  */
}

fn lifetime() {
  /* Require nightly #![feature(closure_lifetime_binder)]
  let f = for<'a> |x: &'a i32| -> &'a i32 { x };
  foo(f);
  */
  //5
  /* Auto-inferred from the bound as for<'a> */
  foo(|x: &i32| x);
  /* For explicit lifetime params and for<'a>
  foo(|x: &i32, _y: &i32| x);
  */
}

// Minimal plrust "user crate" fixture: a couple of pure functions.
// Kept free of anything the plrust lint passes reject (no stdio, no fn
// pointers, no statics, no extern blocks).
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn sum(values: &[i64]) -> i64 {
    values.iter().sum()
}

pub fn greet(name: &str) -> String {
    let mut out = String::from("hello, ");
    out.push_str(name);
    out
}

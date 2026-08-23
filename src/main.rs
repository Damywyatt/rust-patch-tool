fn print_diff(a: &str, b: &str) {
    let lines_a: Vec<&str> = a.lines().collect();
    let lines_b: Vec<&str> = b.lines().collect();
    for line in lines_b {
        if !lines_a.contains(&line) {
            println!("+ {}", line);
        }
    }
}
fn main() {
    print_diff("hello\nworld", "hello\nworld\nrust");
}

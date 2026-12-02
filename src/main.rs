pub fn add_two(a: i32) -> i32 {
    internal_add(a, 2)
}

fn internal_add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    add_two(3);

    if cfg!(target_os = "linux") {
        println!("Running on linux");
    } else {
        println!("Not running on linux");
    }
}

pub fn greeting(name: &str) -> String {
    format!("Hello! {}", name)
}

#[cfg(test)]
mod tests {
    use super::*; // ->(* -> glob) to bring the whole above code inside this module scope

    #[test]
    fn it_works() {}

    #[test]
    fn check_two() {
        assert!(1 + 1 == 2);
    }

    #[test]
    #[should_panic] // -> tells compiler that should panic -> makes failing test pass and vice-versa
    fn check_three() {
        assert!(1 == 2); // -> will do panic
    }

    // tests for above fns
    #[test]
    fn test_add() {
        assert_eq!(5, internal_add(2, 2));
    }

    #[test]
    fn test_greet() {
        assert!(greeting("Rishav").contains("Rishav"));
    }
}

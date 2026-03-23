fn greet(name: &str) -> String {
    format!("Hello, {}! Managed by mise.", name)
}

fn main() {
    let env = std::env::var("PROJECT_ENV").unwrap_or_else(|_| "unknown".to_string());
    println!("{}", greet("mise"));
    println!("Environment: {}", env);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert_eq!(greet("world"), "Hello, world! Managed by mise.");
    }
}

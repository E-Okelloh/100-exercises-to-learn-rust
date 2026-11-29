fn intro() -> &'static str {
    // TODO: fix me 👇
    "I'm ready to Learn Rust!"
}

#[cfg(test)]
mod tests {
    use crate::intro;

    #[test]
    fn test_intro() {
        assert_eq!(intro(), "I'm ready to start modelling a software ticket!");
    }
}

pub fn operation(name: &str) -> fn(&[i64]) -> Option<Vec<i64>> {
    kikizake::lean::mirrors().into_iter().find(|m| m.name == name).unwrap().model
}

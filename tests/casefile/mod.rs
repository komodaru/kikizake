//! One named case cut out of a generated case file or a recorded golden output. The matrix
//! laws used to carry copies of these two cutters; keeping the cutting in one place keeps the
//! `done` line and the next case's header out of every comparison.

/// one case's source, including its end line
pub fn input_case<'a>(cases: &'a str, name: &str) -> &'a str {
    let start = format!("case {name}\n");
    let at = cases.find(&start).unwrap_or_else(|| panic!("missing input case {name}"));
    let rest = &cases[at..];
    let end = rest.find("\nend\n").unwrap_or_else(|| panic!("unterminated input case {name}")) + "\nend\n".len();
    &rest[..end]
}

/// one case's recorded output lines, without the case header or the suite's final done
pub fn golden_case(golden: &str, name: &str) -> Vec<String> {
    let start = format!("case {name}\n");
    let at = golden.find(&start).unwrap_or_else(|| panic!("missing golden case {name}")) + start.len();
    let rest = &golden[at..];
    let end = rest.find("\ncase ").map_or(rest.len(), |k| k + 1);
    let mut lines = rest[..end].lines().map(str::to_string).collect::<Vec<_>>();
    if lines.last().is_some_and(|line| line == "done") {
        lines.pop();
    }
    lines
}

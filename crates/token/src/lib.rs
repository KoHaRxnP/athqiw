#[derive(PartialEq, Clone, Debug)]
pub enum Token {
    Unit,
    Rule,
    Apply,
    Require,
}
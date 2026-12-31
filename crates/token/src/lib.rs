#[derive(PartialEq, Clone, Debug)]
pub enum Token {
    Unit,
    Rule,
    Apply,
    Require,
    Operation,
    Let,
    Mut,

    Comma,
    Lowest, // !:
}
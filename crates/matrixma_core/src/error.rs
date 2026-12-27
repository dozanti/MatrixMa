#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FracError {
    Overflow,
    DivisionByZero,
    InvalidNumber,
}

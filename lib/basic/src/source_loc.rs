#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceLoc {
    pub offset: usize,
}

impl SourceLoc {
    pub fn new(offset: usize) -> Self {
        Self { offset }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceRange {
    pub start: SourceLoc,
    pub end: SourceLoc,
}

impl SourceRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self {
            start: SourceLoc::new(start),
            end: SourceLoc::new(end),
        }
    }
}

pub type Span = SourceRange;

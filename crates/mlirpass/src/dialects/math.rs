use crate::{Dialect, DialectInliner, InlineAll};

pub struct MathDialect;

impl Dialect for MathDialect {
    fn namespace(&self) -> &str {
        "math"
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

use crate::mlir;

/// `#ub.poison`：整个值都是 poison
#[mlir::attr(
    "ub.poison",
    format = ""
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoisonAttr;

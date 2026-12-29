use crate::mlir;

/// 上游 `CombiningKind`：`#vector.kind<add>`
#[mlir::attr(
    "vector.kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum CombiningKind {
    add,
    mul,
    minui,
    minsi,
    minnumf,
    maxui,
    maxsi,
    maxnumf,
    and,
    or,
    xor,
    maximumf = 12,
    minimumf = 11,
}

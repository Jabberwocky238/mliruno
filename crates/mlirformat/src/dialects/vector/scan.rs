use super::*;

use mlircontext::Attr;

#[mlir::op(
    "vector.scan",
    format = "$kind `,` $source `,` $initial_value attr-dict `:` type($source) `,` type($initial_value)",
    traits(Pure, AllTypesMatch(source, dest), AllTypesMatch(initial_value, accumulated_value))
)]
pub struct ScanOp {
    pub source: ValueId,
    pub initial_value: ValueId,
    pub kind: CombiningKind,
    #[attr(int = "i64")]
    pub reduction_dim: Attr,
    pub inclusive: Attr,
    pub dest: Ty,
    pub accumulated_value: Ty,
}

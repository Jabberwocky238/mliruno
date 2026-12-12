use super::*;

/// Represents a runtime assertion that an i1 is `true`
#[mlir::op(
    "shape.cstr_require",
    format = "$pred `,` $msg attr-dict"
)]
pub struct CstrRequireOp {
    #[dtype(is = i1)]
    pub pred: ValueId,
    pub msg: String,
    pub result: Type<'static>,
}

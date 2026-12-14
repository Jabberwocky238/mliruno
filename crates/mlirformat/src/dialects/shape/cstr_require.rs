use super::*;

/// Represents a runtime assertion that an i1 is `true`
#[mlir::op(
    "shape.cstr_require",
    format = "$pred `,` $msg attr-dict",
    traits(I1(pred), AnyTypeOf<Shape_WitnessType>(result))
)]
pub struct CstrRequireOp {
    #[dtype(is = i1)]
    pub pred: ValueId,
    pub msg: String,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'static>,
}

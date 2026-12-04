#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.atomic.write`: performs an atomic write
///
/// This operation performs an atomic write.
///
/// The operand `x` is the address to where the `expr` is atomically
/// written w.r.t. multiple threads. The evaluation of `expr` need not be
/// atomic w.r.t. the write to address. In general, the type(x) must
/// dereference to type(expr).
#[mlir::op("acc.atomic.write", format = "oilist( `if` `(` $ifCond `)` ) $x `=` $expr `:` type($x) `,` type($expr) attr-dict")]
pub struct AtomicWriteOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(expr_ty)]
    pub expr: ValueId,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub x_ty: Type<'a>,
    pub expr_ty: Type<'a>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

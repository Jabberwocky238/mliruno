#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.atomic.read`: performs an atomic read
///
/// This operation performs an atomic read.
///
/// The operand `x` is the address from where the value is atomically read.
/// The operand `v` is the address where the value is stored after reading.
#[mlir::op("acc.atomic.read", format = "oilist( `if` `(` $ifCond `)` ) $v `=` $x `:` type($v) `,` type($x) `,` $element_type attr-dict", ods("element_type" = C::Type(None)))]
pub struct AtomicReadOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(v_ty)]
    pub v: ValueId,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub element_type: Attribute<'a>,
    pub x_ty: Type<'a>,
    pub v_ty: Type<'a>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

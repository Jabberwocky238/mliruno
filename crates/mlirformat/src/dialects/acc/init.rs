#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.init`: init operation
///
/// The "acc.init" operation represents the OpenACC init executable
/// directive.
///
/// Example:
///
/// ```mlir
/// acc.init
/// acc.init device_num(%dev1 : i32)
/// ```
#[mlir::op("acc.init", format = "oilist(`device_num` `(` $deviceNum `:` type($deviceNum) `)` | `if` `(` $ifCond `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments))]
pub struct InitOp<'a> {
    #[slot(device_num_ty, name = "deviceNum")]
    pub device_num: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub device_types: Option<Attribute<'a>>,
    pub device_num_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

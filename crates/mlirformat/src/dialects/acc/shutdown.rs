#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.shutdown`: shutdown operation
///
/// The "acc.shutdown" operation represents the OpenACC shutdown executable
/// directive.
///
/// Example:
///
/// ```mlir
/// acc.shutdown
/// acc.shutdown device_num(%dev1 : i32)
/// ```
#[mlir::op("acc.shutdown", format = "oilist(`device_num` `(` $deviceNum `:` type($deviceNum) `)` |`if` `(` $ifCond `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments))]
pub struct ShutdownOp<'a> {
    #[slot(device_num_ty, name = "deviceNum")]
    pub device_num: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub device_types: Option<Attribute<'a>>,
    pub device_num_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

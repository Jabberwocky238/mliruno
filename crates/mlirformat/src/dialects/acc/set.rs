#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.set`: set operation
///
/// The "acc.set" operation represents the OpenACC set directive.
///
/// Example:
///
/// ```mlir
/// acc.set device_num(%dev1 : i32)
/// ```
#[mlir::op("acc.set", format = "oilist(`default_async` `(` $defaultAsync `:` type($defaultAsync) `)` | `device_num` `(` $deviceNum `:` type($deviceNum) `)` | `if` `(` $ifCond `)` ) attr-dict-with-keyword", traits(AttrSizedOperandSegments), effects(write(op, resource = "CurrentDeviceIdResource")), ods("device_type" = C::DialectCases("acc.device_type", Pick::OneOf(&["none", "star", "default", "host", "multicore", "nvidia", "radeon"]))))]
pub struct SetOp<'a> {
    #[slot(default_async_ty, name = "defaultAsync")]
    pub default_async: Vec<ValueId>,
    #[slot(device_num_ty, name = "deviceNum")]
    pub device_num: Vec<ValueId>,
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[attr(dialect = "acc.device_type")]
    pub device_type: Option<Attribute<'a>>,
    pub default_async_ty: Vec<Type<'a>>,
    pub device_num_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from rocdl.gen.rs ----

///
/// Note: In the general case, prefer the conventional `arith`, `math`, or `llvm` ops over this.
/// Use this ROCDL-specific operation only when you fully understand its implication and
/// when it is strictly necessary. This op is usually chosen when a small loss in precision is
/// acceptable in exchange for higher execution speed.
///
/// Example:
/// ```mlir
/// %0 = rocdl.cos %a f32 -> f32
/// ```
#[mlir::op("rocdl.cos", format = "$arg qualified(type($arg)) attr-dict `->` qualified(type($res))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ROCDLCos<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

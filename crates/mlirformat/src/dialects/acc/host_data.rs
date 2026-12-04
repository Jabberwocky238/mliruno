#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.host_data`: host_data construct
///
/// The "acc.host_data" operation represents the OpenACC host_data construct.
///
/// Example:
///
/// ```mlir
/// %0 = acc.use_device varPtr(%a : !llvm.ptr) -> !llvm.ptr
/// acc.host_data dataOperands(%0 : !llvm.ptr) {
///
/// }
/// ```
#[mlir::op("acc.host_data", format = "oilist( `if` `(` $ifCond `)` | `dataOperands` `(` $dataClauseOperands `:` type($dataClauseOperands) `)` ) $region attr-dict-with-keyword", traits(AttrSizedOperandSegments), effects(write(op, resource = "ConstructResource"), read(op, resource = "CurrentDeviceIdResource")), ods("ifPresent" = C::Unit))]
pub struct HostDataOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    #[slot(data_clause_operands_ty, name = "dataClauseOperands")]
    pub data_clause_operands: Vec<ValueId>,
    #[attr(name = "ifPresent")]
    pub if_present: bool,
    pub region: RegionId,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
    pub data_clause_operands_ty: Vec<Type<'a>>,
}

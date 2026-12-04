#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockstore`: subgroup block store
///
/// Writes one or more components of `val` for each invocation
/// in the subgroup to the specified `ptr` as a block operation.
/// The data is written strided, so the first value is written to:
/// ```text
///   ptr[ SubgroupLocalInvocationId ]
/// ```
/// and the second value is written to:
/// ```text
///   ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// ```
/// `val` type may be a scalar or vector type of scalar element type.
///
/// The parameters are:
///   * `ptr` - the base address to store to. Must be uniform across subgroup.
///   * `val` - the value to store
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Example:
/// ```mlir
///   xevm.blockstore %ptr, %val
///     <{cache_control=#xevm.store_cache_control<L1uc_L2uc_L3uc>}>
///     : (!llvm.ptr<1>, vector<4xi16>)
/// ```
#[mlir::op("xevm.blockstore", format = "$ptr `,` $val prop-dict attr-dict `:` `(` qualified(type($ptr)) `,` qualified(type($val)) `)`", effects(write(operand = 0)), ods("cache_control" = C::DialectCases("xevm.store_cache_control", Pick::OneOf(&["Use_Default", "L1uc_L2uc_L3uc", "L1uc_L2uc_L3wb", "L1uc_L2wb_L3uc", "L1uc_L2wb_L3wb", "L1wt_L2uc_L3uc", "L1wt_L2uc_L3wb", "L1wt_L2wb_L3uc", "L1wt_L2wb_L3wb", "L1s_L2uc_L3uc", "L1s_L2uc_L3wb", "L1s_L2wb_L3uc", "L1s_L2wb_L3wb", "L1wb_L2uc_L3uc", "L1wb_L2wb_L3uc", "L1wb_L2uc_L3wb"]))))]
pub struct BlockStoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "xevm.store_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub val_ty: Type<'a>,
}

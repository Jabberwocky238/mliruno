#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockload`: subgroup block load
///
/// Reads one or more components of Result data for each invocation
/// in the subgroup from the specified `ptr` as a block operation.
/// The data is read strided, so the first value read is:
/// ```text
///   ptr[ SubgroupLocalInvocationId ]
/// ```
/// and the second value read is:
/// ```text
///   ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// ```
/// Result type may be a scalar or vector type of scalar element type.
///
/// The parameters are:
///   * `ptr` - the base address to load from. Must be uniform across subgroup.
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Example:
/// ```mlir
///   %loaded_a = xevm.blockload %src,
///                   <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}>
///                 : (!llvm.ptr<1>) -> vector<4xi16>
/// ```
#[mlir::op("xevm.blockload", format = "$ptr prop-dict attr-dict `:` functional-type($ptr, $res)", results(res), effects(read(operand = 0)), ods("cache_control" = C::DialectCases("xevm.load_cache_control", Pick::OneOf(&["Use_Default", "L1uc_L2uc_L3uc", "L1uc_L2uc_L3c", "L1uc_L2c_L3uc", "L1uc_L2c_L3c", "L1c_L2uc_L3uc", "L1c_L2uc_L3c", "L1c_L2c_L3uc", "L1c_L2c_L3c", "L1s_L2uc_L3uc", "L1s_L2uc_L3c", "L1s_L2c_L3uc", "L1s_L2c_L3c", "ir"]))))]
pub struct BlockLoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}

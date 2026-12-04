#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.alloc`: Tcgen05 alloc operation
///
/// The `tcgen05.alloc` Op allocates tensor core memory for
/// the amount specified by `nCols` and writes the destination
/// address to the `addr` argument. The `nCols` operand specifies the
/// number of columns to be allocated and it must be a power-of-two.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-memory-alloc-manage-instructions)
#[mlir::op("nvvm.tcgen05.alloc", format = "$addr `,` $nCols attr-dict `:` qualified(type($addr)) `,` qualified(type($nCols))", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct Tcgen05AllocOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(n_cols_ty, name = "nCols")]
    pub n_cols: ValueId,
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub n_cols_ty: Type<'a>,
}

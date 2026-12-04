#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.dealloc`: Tcgen05 dealloc operation
///
/// The `tcgen05.dealloc` Op de-allocates the tensor core memory
/// specified by `tmemAddr`, which must be from a previous tensor
/// memory allocation. The `nCols` operand specifies the number
/// of columns to be de-allocated, and it must be a power-of-two.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-memory-alloc-manage-instructions)
#[mlir::op("nvvm.tcgen05.dealloc", format = "$taddr `,` $nCols attr-dict `:` qualified(type($taddr)) `,` qualified(type($nCols))", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct Tcgen05DeallocOp<'a> {
    #[slot(taddr_ty)]
    pub taddr: ValueId,
    #[slot(n_cols_ty, name = "nCols")]
    pub n_cols: ValueId,
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub taddr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub n_cols_ty: Type<'a>,
}

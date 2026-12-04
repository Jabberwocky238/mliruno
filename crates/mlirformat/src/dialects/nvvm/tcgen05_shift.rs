#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.shift`: Tcgen05 shift operation
///
/// The `tcgen05.shift` is an asynchronous instruction which initiates
/// the shifting of 32-byte elements downwards across all the rows,
/// except the last, by one row. The operand `taddr` specifies the base
/// address of the matrix in Tensor Memory whose rows must be down shifted.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-instructions-tcgen05-shift)
#[mlir::op("nvvm.tcgen05.shift", format = "$taddr attr-dict `:` qualified(type($taddr))", traits(NVVMRequiresSM = [1003, 1013, 1033, 1103]), ods("group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))))]
pub struct Tcgen05ShiftOp<'a> {
    #[slot(taddr_ty)]
    pub taddr: ValueId,
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<6>", strip = "llvm.ptr")]
    pub taddr_ty: Type<'a>,
}

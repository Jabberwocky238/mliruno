#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.st.bulk`: Bulk Store Op
///
/// Initializes a region of shared memory at the address given by `addr`.
/// The `size` operand specifies the number of bytes to initialize and must be
/// a multiple of 8.
/// The `initVal` operand specifies the value to initialize the memory to. The
/// only supported value is 0.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-st-bulk)
#[mlir::op("nvvm.st.bulk", format = "$addr `,` `size` `=` $size (`,` `init` `=` $initVal^)? attr-dict `:` type($addr)", ods("initVal" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Any, K::Integer]))]
pub struct BulkStoreOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[attr(name = "initVal", int = "i64", default = "0")]
    pub init_val: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub size_ty: Type<'a>,
}

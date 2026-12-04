#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.commit`: Tcgen05 commit operations
///
/// The `tcgen05.commit` makes the *mbarrier object*, specified by
/// the operand `addr`, track the completion of all the prior
/// async-tcgen05 operations initiated by the executing thread.
/// The multicast variants allow signaling on the *mbarrier objects*
/// of multiple CTAs within the cluster. Operand `multicastMask`,
/// when present, specifies the destination CTAs in the cluster such
/// that each bit position in the 16-bit `multicastMask` operand
/// corresponds to the `nvvm.read.ptx.sreg.ctaid` of the destination CTA.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen-async-sync-operations-commit)
#[mlir::op("nvvm.tcgen05.commit", format = "$addr (`,` `multicast_mask` `=` $multicastMask^)? attr-dict `:` type($addr, $multicastMask)", traits(NVVMRequiresSM = [1002, 1012, 1102]), ods("group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))))]
pub struct Tcgen05CommitOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(multicast_mask_ty, name = "multicastMask")]
    pub multicast_mask: Vec<ValueId>,
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    #[dtype(is = i16)]
    pub multicast_mask_ty: Type<'a>,
}

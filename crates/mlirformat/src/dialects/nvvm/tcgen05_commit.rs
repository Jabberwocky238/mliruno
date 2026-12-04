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
#[mlir::op(
    "nvvm.tcgen05.commit",
    format = "$addr (`,` `multicast_mask` `=` $multicastMask^)? attr-dict `:` type($addr, $multicastMask)",
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods("group" = C::DialectCases(
        "nvvm.cta_group",
        Pick::OneOf(&[
            "cta_1",
            "cta_2"
        ])
    )),
    types(
        "addr" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ])
        ]),
        "multicastMask" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        )
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_commit_accept_0 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_commit_generic(%barrier : !llvm.ptr, %cta_mask : i16) {
  nvvm.tcgen05.commit %barrier : !llvm.ptr

  nvvm.tcgen05.commit %barrier {group = #nvvm.cta_group<cta_2>} : !llvm.ptr

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask : !llvm.ptr, i16

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i16
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_commit_shared(%barrier : !llvm.ptr<3>, %cta_mask : i16) {
  nvvm.tcgen05.commit %barrier : !llvm.ptr<3>

  nvvm.tcgen05.commit %barrier {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask : !llvm.ptr<3>, i16

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i16
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_commit_generic(%arg0: !llvm.ptr, %arg1: i16) {
    nvvm.tcgen05.commit %arg0 : !llvm.ptr
    nvvm.tcgen05.commit %arg0 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 : !llvm.ptr, i16
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i16
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_commit_shared(%arg0: !llvm.ptr<3>, %arg1: i16) {
    nvvm.tcgen05.commit %arg0 : !llvm.ptr<3>
    nvvm.tcgen05.commit %arg0 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 : !llvm.ptr<3>, i16
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i16
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i16)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_commit_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: i16):
    "nvvm.tcgen05.commit"(%arg2) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr) -> ()
    "nvvm.tcgen05.commit"(%arg2) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr) -> ()
    "nvvm.tcgen05.commit"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr, i16) -> ()
    "nvvm.tcgen05.commit"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr, i16) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i16)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_commit_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i16):
    "nvvm.tcgen05.commit"(%arg0) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>) -> ()
    "nvvm.tcgen05.commit"(%arg0) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>) -> ()
    "nvvm.tcgen05.commit"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>, i16) -> ()
    "nvvm.tcgen05.commit"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>, i16) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

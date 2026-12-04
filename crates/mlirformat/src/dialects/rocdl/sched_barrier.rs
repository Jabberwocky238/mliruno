#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a scheduling barrier with the given mask. The mask is a
/// bitfield that controls which instruction types may be scheduled
/// across the barrier. The mask values mirror the `llvm.amdgcn.sched.barrier`
/// intrinsic's documented mask values and the AMDGPU backend's
/// `SchedGroupMask` enum.
///
/// Example:
/// ```mlir
/// // Scheduling barrier with no instructions allowed to cross.
/// rocdl.sched.barrier none
///
/// // Allow VALU and all VMEM instructions to cross.
/// rocdl.sched.barrier valu|all_vmem
/// ```
#[mlir::op(
    "rocdl.sched.barrier",
    format = "$mask attr-dict",
    ods("mask" = C::Dialect("rocdl.sched_group_mask"))
)]
pub struct SchedBarrier<'a> {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub mask: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sched_barrier_doc {
            input: r#"// Scheduling barrier with no instructions allowed to cross.
rocdl.sched.barrier none

// Allow VALU and all VMEM instructions to cross.
rocdl.sched.barrier valu|all_vmem
"#,
            custom: r#"module {
  rocdl.sched.barrier none
  rocdl.sched.barrier valu|all_vmem
}

"#,
            generic: r#""builtin.module"() ({
  "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask none>}> : () -> ()
  "rocdl.sched.barrier"() <{mask = #rocdl<sched_group_mask valu|all_vmem>}> : () -> ()
}) : () -> ()

"#,
        }
    }
}

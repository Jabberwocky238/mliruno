#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.sched_barrier`: Barrier that limits the backend scheduler of instruction movement
///
/// `amdgpu.sched_barrier` serves as a barrier that could be
/// configured to restrict movements of instructions through it as
/// defined by the ROCDL scheduling group mask enum.
#[mlir::op(
    "amdgpu.sched_barrier",
    format = "`allow` `=` $opts attr-dict",
    ods("opts" = C::Dialect("rocdl.sched_group_mask"))
)]
pub struct SchedBarrierOp<'a> {
    #[attr(dialect = "rocdl<sched_group_mask")]
    pub opts: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sched_barrier_upstream {
            input: r#"func.func @sched_barrier() {
  amdgpu.sched_barrier allow = none
  amdgpu.sched_barrier allow = valu|all_vmem
  amdgpu.sched_barrier allow = all
  func.return
}
"#,
            custom: r#"module {
  func.func @sched_barrier() {
    amdgpu.sched_barrier allow = none
    amdgpu.sched_barrier allow = valu|all_vmem
    amdgpu.sched_barrier allow = all
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "sched_barrier"}> ({
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask none>}> : () -> ()
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask valu|all_vmem>}> : () -> ()
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask all>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

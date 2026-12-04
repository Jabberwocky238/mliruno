#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ds_barrier_state_pending_count`: Extract the pending count of a barrier state.
///
/// Extract the pending count of the `!amdgpu.ds_barrier_state` `state` as a 32-bit value.
///
/// Example:
/// ```mlir
/// %pending = amdgpu.ds_barrier_state_pending_count %state : !amdgpu.ds_barrier_state -> i32
/// ```
#[mlir::op(
    "amdgpu.ds_barrier_state_pending_count",
    format = "$state attr-dict `:` type($state) `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Integer]),
    types(
        "state" = Tp::Dialect("amdgpu.ds_barrier_state"),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct DsBarrierStatePendingCountOp<'a> {
    #[slot(state_ty)]
    pub state: ValueId,
    #[dtype(is = "!amdgpu.ds_barrier_state")]
    pub state_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_barrier_state_pending_count_doc {
            input: r#"func.func @f(%state: !amdgpu.ds_barrier_state) {
  %pending = amdgpu.ds_barrier_state_pending_count %state : !amdgpu.ds_barrier_state -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !amdgpu.ds_barrier_state) {
    %0 = amdgpu.ds_barrier_state_pending_count %arg0 : !amdgpu.ds_barrier_state -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.ds_barrier_state) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !amdgpu.ds_barrier_state):
    %0 = "amdgpu.ds_barrier_state_pending_count"(%arg0) : (!amdgpu.ds_barrier_state) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

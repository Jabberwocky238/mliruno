#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// If the $kind attribute is set to `wait`, it causes the
/// executing thread to wait until all prerequisite grids in flight
/// have completed and all the memory operations from the prerequisite grids
/// are performed and made visible to the current grid.
///
/// When the $kind is launch_dependents, it signals that specific dependents
/// the runtime system designated to react to this instruction can be scheduled
/// as soon as all other CTAs in the grid issue the same instruction or have
/// completed.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-griddepcontrol)
#[mlir::op(
    "nvvm.griddepcontrol",
    format = "$kind attr-dict",
    ods("kind" = C::Dialect("nvvm.grid_dep_action"))
)]
pub struct GriddepcontrolOp<'a> {
    #[attr(dialect = "nvvm<grid_dep_action")]
    pub kind: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept griddepcontrol_accept_0 {
            input: r#"llvm.func @nvvm_griddepcontrol_wait() {
  nvvm.griddepcontrol wait
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_griddepcontrol_wait() {
    nvvm.griddepcontrol wait
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_griddepcontrol_wait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.griddepcontrol"() <{kind = #nvvm<grid_dep_action wait>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept griddepcontrol_accept_1 {
            input: r#"llvm.func @nvvm_griddepcontrol_launch_dependents() {
  nvvm.griddepcontrol launch_dependents
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_griddepcontrol_launch_dependents() {
    nvvm.griddepcontrol launch_dependents
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_griddepcontrol_launch_dependents", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.griddepcontrol"() <{kind = #nvvm<grid_dep_action launch_dependents>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

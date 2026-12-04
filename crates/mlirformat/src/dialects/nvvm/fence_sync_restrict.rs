#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.fence.sync_restrict`: Uni-directional thread fence operation
///
/// The `nvvm.fence.sync_restrict` Op restricts the class of memory
/// operations for which the fence instruction provides the memory ordering guarantees.
/// `sync_restrict` restricts `acquire` memory semantics to `shared_cluster` and
/// `release` memory semantics to `shared_cta` with cluster scope.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.fence.sync_restrict",
    format = "attr-dict",
    ods("order" = C::DialectCases(
        "nvvm.mem_order",
        Pick::OneOf(&[
            "acquire",
            "release"
        ])
    ))
)]
pub struct FenceSyncRestrictOp<'a> {
    #[attr(dialect = "nvvm.mem_order")]
    pub order: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_sync_restrict_written {
            input: r#"func.func @f() {
  "nvvm.fence.sync_restrict"() <{order = #nvvm.mem_order<acquire>}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.fence.sync_restrict {order = #nvvm.mem_order<acquire>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.fence.sync_restrict"() <{order = #nvvm.mem_order<acquire>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

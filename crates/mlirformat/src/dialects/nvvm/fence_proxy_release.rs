#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.fence.proxy.release`: Uni-directional proxy fence operation with release semantics
///
/// `fence.proxy.release` is a uni-directional fence used to establish ordering
/// between a prior memory access performed via the generic proxy and a
/// subsequent memory access performed via the tensormap proxy. `fence.proxy.release`
/// operation can form a release sequence that synchronizes with an acquire
/// sequence that contains the fence.proxy.acquire proxy fence operation
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.fence.proxy.release",
    format = "$scope (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
    ods(
        "scope" = C::DialectCases(
            "nvvm.mem_scope",
            Pick::OneOf(&[
                "cta",
                "cluster",
                "gpu",
                "sys"
            ])
        ),
        "fromProxy" = C::DialectCases(
            "nvvm.proxy_kind",
            Pick::OneOf(&[
                "alias",
                "async",
                "async.global",
                "async.shared",
                "tensormap",
                "generic"
            ])
        ),
        "toProxy" = C::DialectCases(
            "nvvm.proxy_kind",
            Pick::OneOf(&[
                "alias",
                "async",
                "async.global",
                "async.shared",
                "tensormap",
                "generic"
            ])
        )
    )
)]
pub struct FenceProxyReleaseOp<'a> {
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'a>,
    #[attr(name = "fromProxy", dialect = "nvvm.proxy_kind", default = "<generic>")]
    pub from_proxy: Option<Attribute<'a>>,
    #[attr(name = "toProxy", dialect = "nvvm.proxy_kind", default = "<tensormap>")]
    pub to_proxy: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_proxy_release_written {
            input: r#"func.func @f() {
  "nvvm.fence.proxy.release"() <{scope = #nvvm.mem_scope<cta>}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.fence.proxy.release <cta>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.fence.proxy.release"() <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cta>, toProxy = #nvvm.proxy_kind<tensormap>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

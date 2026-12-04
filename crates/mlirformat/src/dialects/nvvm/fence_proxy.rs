#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Fence operation with proxy to establish an ordering between memory accesses
/// that may happen through different proxies.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.fence.proxy",
    format = "attr-dict",
    ods(
        "kind" = C::DialectCases(
            "nvvm.proxy_kind",
            Pick::NoneOf(&[
                "tensormap",
                "generic"
            ])
        ),
        "space" = C::DialectCases(
            "nvvm.shared_space",
            Pick::OneOf(&[
                "cta",
                "cluster"
            ])
        )
    )
)]
pub struct FenceProxyOp<'a> {
    #[attr(dialect = "nvvm.proxy_kind")]
    pub kind: Attribute<'a>,
    #[attr(dialect = "nvvm.shared_space")]
    pub space: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_proxy_upstream {
            input: r#"llvm.func @nvvm_fence_proxy() {
  nvvm.fence.proxy {kind = #nvvm.proxy_kind<alias>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.global>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_fence_proxy() {
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<alias>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.global>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_proxy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<alias>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.global>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

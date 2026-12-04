#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.fence.proxy.sync_restrict`: Uni-directional proxy fence operation with sync_restrict
///
/// The `nvvm.fence.proxy.sync_restrict` Op used to establish
/// ordering between a prior memory access performed between proxies. Currently,
/// the ordering is only supported between async and generic proxies. `sync_restrict`
/// restricts `acquire` memory semantics to `shared_cluster` and `release` memory
/// semantics to `shared_cta` with cluster scope.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.fence.proxy.sync_restrict",
    format = "attr-dict",
    ods(
        "order" = C::DialectCases(
            "nvvm.mem_order",
            Pick::OneOf(&[
                "acquire",
                "release"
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
pub struct FenceProxySyncRestrictOp<'a> {
    #[attr(dialect = "nvvm.mem_order")]
    pub order: Attribute<'a>,
    #[attr(name = "fromProxy", dialect = "nvvm.proxy_kind", default = "<generic>")]
    pub from_proxy: Option<Attribute<'a>>,
    #[attr(name = "toProxy", dialect = "nvvm.proxy_kind", default = "<async>")]
    pub to_proxy: Option<Attribute<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_proxy_sync_restrict_written {
            input: r#"func.func @f() {
  "nvvm.fence.proxy.sync_restrict"() <{order = #nvvm.mem_order<acquire>}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.fence.proxy.sync_restrict {order = #nvvm.mem_order<acquire>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.fence.proxy.sync_restrict"() <{fromProxy = #nvvm.proxy_kind<generic>, order = #nvvm.mem_order<acquire>, toProxy = #nvvm.proxy_kind<async>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

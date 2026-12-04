#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.fence.proxy.acquire`: Uni-directional proxy fence operation with acquire semantics
///
/// `fence.proxy.acquire` is a uni-directional fence used to establish ordering
/// between a prior memory access performed via the generic proxy and a
/// subsequent memory access performed via the tensormap proxy
///
/// The address operand `addr` and the operand `size` together specify the
/// memory range `[addr, addr+size)` on which the ordering guarantees on the
/// memory accesses across the proxies is to be provided. The only supported
/// value for the `size` operand is 128 and must be an immediate. Generic Addressing
/// is used unconditionally, and the address specified by the operand `addr` must
/// fall within the `.global` state space. Otherwise, the behavior is undefined
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-membar)
#[mlir::op(
    "nvvm.fence.proxy.acquire",
    format = "$scope $addr `,` $size (`from_proxy` `=` $fromProxy^)? (`to_proxy` `=` $toProxy^)? attr-dict",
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
    ),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "addr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(0)
        ]),
        "size" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct FenceProxyAcquireOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[attr(dialect = "nvvm.mem_scope")]
    pub scope: Attribute<'a>,
    #[attr(name = "fromProxy", dialect = "nvvm.proxy_kind", default = "<generic>")]
    pub from_proxy: Option<Attribute<'a>>,
    #[attr(name = "toProxy", dialect = "nvvm.proxy_kind", default = "<tensormap>")]
    pub to_proxy: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr", strip = "llvm.ptr")]
    pub addr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fence_proxy_acquire_written {
            input: r#"func.func @f(%a0: !llvm.ptr, %a1: i32) {
  "nvvm.fence.proxy.acquire"(%a0, %a1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr, %arg1: i32) {
    nvvm.fence.proxy.acquire <cta> %arg0, %arg1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "nvvm.fence.proxy.acquire"(%arg0, %arg1) <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cta>, toProxy = #nvvm.proxy_kind<tensormap>}> : (!llvm.ptr, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

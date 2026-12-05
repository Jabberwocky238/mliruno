#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.global_prefetch`: Prefetch data to caches.
///
/// Prefetches a cache line to high-level caches using the aligned address of
/// the source `memref` and an offset provided by the indices of the element
/// containing the cache line. This provides temporal hints (e.g., regular
/// or high-priority). Note that out-of-bounds access is allowed in
/// speculative mode. The provided memref must be in the global address space
/// (`#gpu.address_space<global>` or 1).
///
/// This operation was introduced in gfx1250.
///
/// Example:
/// ```mlir
/// amdgpu.global_prefetch %src[%i, %j] RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
/// ```
#[mlir::op(
    "amdgpu.global_prefetch",
    verifier,
    format = "$src `[` $indices `]` $temporalHint $cacheScope (`speculative` $speculative^)? attr-dict `:` qualified(type($src))",
    effects(
        write(op),
        read(op)
    ),
    ods(
        "temporalHint" = C::Dialect("amdgpu.load_temporal_hint"),
        "cacheScope" = C::Dialect("amdgpu.cache_scope"),
        "speculative" = C::Unit
    ),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct GlobalPrefetchOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "temporalHint", dialect = "amdgpu<load_temporal_hint")]
    pub temporal_hint: Attribute<'a>,
    #[attr(name = "cacheScope", dialect = "amdgpu<cache_scope")]
    pub cache_scope: Attribute<'a>,
    pub speculative: bool,
    pub src_ty: Type<'a>,
    #[dtype(is = i64)]
    pub indices_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GlobalPrefetchOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} source indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_prefetch_accept_0 {
            input: r#"func.func @glb_prefetch0(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] HT WGP : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch1(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] HT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch2(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] RT DEV speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch3(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] NT_RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}
"#,
            custom: r#"module {
  func.func @glb_prefetch0(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] HT WGP : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch1(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] HT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch2(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] RT DEV speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch3(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] NT_RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch0"}> ({
  ^bb0(%arg9: memref<64x64xf16, #gpu.address_space<global>>, %arg10: i64, %arg11: i64):
    "amdgpu.global_prefetch"(%arg9, %arg10, %arg11) <{cacheScope = #amdgpu<cache_scope WGP>, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch1"}> ({
  ^bb0(%arg6: memref<64x64xf16, #gpu.address_space<global>>, %arg7: i64, %arg8: i64):
    "amdgpu.global_prefetch"(%arg6, %arg7, %arg8) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch2"}> ({
  ^bb0(%arg3: memref<64x64xf16, #gpu.address_space<global>>, %arg4: i64, %arg5: i64):
    "amdgpu.global_prefetch"(%arg3, %arg4, %arg5) <{cacheScope = #amdgpu<cache_scope DEV>, speculative, temporalHint = #amdgpu<load_temporal_hint RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch3"}> ({
  ^bb0(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64):
    "amdgpu.global_prefetch"(%arg0, %arg1, %arg2) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint NT_RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify global_prefetch_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch0"}> ({
  ^bb0(%arg9: memref<64x64xf16, #gpu.address_space<global>>, %arg10: i64, %arg11: i64):
    "amdgpu.global_prefetch"(%arg9) <{cacheScope = #amdgpu<cache_scope WGP>, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch1"}> ({
  ^bb0(%arg6: memref<64x64xf16, #gpu.address_space<global>>, %arg7: i64, %arg8: i64):
    "amdgpu.global_prefetch"(%arg6, %arg7, %arg8) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch2"}> ({
  ^bb0(%arg3: memref<64x64xf16, #gpu.address_space<global>>, %arg4: i64, %arg5: i64):
    "amdgpu.global_prefetch"(%arg3, %arg4, %arg5) <{cacheScope = #amdgpu<cache_scope DEV>, speculative, temporalHint = #amdgpu<load_temporal_hint RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch3"}> ({
  ^bb0(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64):
    "amdgpu.global_prefetch"(%arg0, %arg1, %arg2) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint NT_RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.global_prefetch' op expected 2 source indices, got 0"#,
        }
    }
}

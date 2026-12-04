#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.prefetch`: Brings the cache line containing an address into the specified cache level
///
/// Prefetches the cache line containing the address given by `addr`. The
/// operand may be a global, local, or generic pointer. When `tensormap` is
/// specified, the operand may instead be a constant or generic pointer. If the
/// address maps to shared memory, the operation has no effect.
///
/// At most one of `cacheLevel` or `tensormap` may be present. The `cacheLevel`
/// attribute selects the target cache level. When combined with `uniform`, the
/// prefetch is performed to the uniform cache, in which case `addr` must be a
/// generic pointer.
///
/// When `tensormap` is used, the line containing `addr` is brought from the
/// constant or parameter state space for later use by `cp.async.bulk.tensor`.
/// If `in_param_space` is specified, the generic pointer is interpreted as
/// referring to the parameter state space.
///
/// `uniform` can be specified after the `cacheLevel` to indicate that the
/// prefetch is performed to the specified uniform cache level. If `uniform` is
/// specified, `addr` must be a generic address pointer and no operation is
/// performed if `addr` maps to a `const`, `local`, or `shared` memory location.
///
/// The `evictPriority` attribute is optional and specifies the cache eviction
/// priority when `cacheLevel` is L2.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-prefetch-prefetchu)
#[mlir::op(
    "nvvm.prefetch",
    format = "(`level` `=` $cacheLevel^ (`uniform` $uniform^)? `,`)? (`tensormap` $tensormap^ (`in_param_space` $in_param_space^)? `,`)? (`evict_priority` `=` $evictPriority^ `,`)? $addr (`,` `predicate` `=` $predicate^)? attr-dict `:` type($addr, $predicate)",
    ods(
        "cacheLevel" = C::Dialect("nvvm.prefetch_cache_level"),
        "evictPriority" = C::Dialect("nvvm.cache_eviction_priority"),
        "tensormap" = C::Unit,
        "uniform" = C::Unit,
        "in_param_space" = C::Unit
    ),
    types(
        "addr" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(1)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(5)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(0)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(4)
            ])
        ]),
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct PrefetchOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(name = "cacheLevel", dialect = "nvvm<prefetch_cache_level")]
    pub cache_level: Option<Attribute<'a>>,
    #[attr(name = "evictPriority", dialect = "nvvm<cache_eviction_priority")]
    pub evict_priority: Option<Attribute<'a>>,
    pub tensormap: bool,
    pub uniform: bool,
    pub in_param_space: bool,
    pub addr_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept prefetch_accept_0 {
            input: r#"llvm.func @test_nvvm_prefetch(%desc : !llvm.ptr, %pred : i1) {
  nvvm.prefetch tensormap, %desc : !llvm.ptr
  nvvm.prefetch tensormap, %desc, predicate = %pred : !llvm.ptr, i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_nvvm_prefetch(%arg0: !llvm.ptr, %arg1: i1) {
    nvvm.prefetch tensormap, %arg0 : !llvm.ptr
    nvvm.prefetch tensormap, %arg0, predicate = %arg1 : !llvm.ptr, i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i1)>, linkage = #llvm.linkage<external>, sym_name = "test_nvvm_prefetch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i1):
    "nvvm.prefetch"(%arg0) <{tensormap}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg0, %arg1) <{tensormap}> : (!llvm.ptr, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_1 {
            input: r#"llvm.func @prefetch_L1(%gen_ptr: !llvm.ptr, %local_ptr: !llvm.ptr<5>, %global_ptr: !llvm.ptr<1>) {
  nvvm.prefetch level = L1, %gen_ptr : !llvm.ptr<0>
  nvvm.prefetch level = L1, %local_ptr : !llvm.ptr<5>
  nvvm.prefetch level = L1, %global_ptr : !llvm.ptr<1>
  llvm.return
}

llvm.func @prefetch_L2(%gen_ptr: !llvm.ptr, %local_ptr: !llvm.ptr<5>, %global_ptr: !llvm.ptr<1>) {
  nvvm.prefetch level = L2, %gen_ptr : !llvm.ptr<0>
  nvvm.prefetch level = L2, %local_ptr : !llvm.ptr<5>
  nvvm.prefetch level = L2, %global_ptr : !llvm.ptr<1>
  llvm.return
}

llvm.func @prefetch_L2_eviction_priority(%global_ptr: !llvm.ptr<1>) {
  nvvm.prefetch level = L2, evict_priority = evict_last, %global_ptr : !llvm.ptr<1>
  nvvm.prefetch level = L2, evict_priority = evict_normal, %global_ptr : !llvm.ptr<1>
  llvm.return
}

llvm.func @prefetch_L1_uniform(%gen_ptr: !llvm.ptr) {
  nvvm.prefetch level = L1 uniform, %gen_ptr : !llvm.ptr
  llvm.return
}

llvm.func @prefetch_tensormap(%gen_ptr: !llvm.ptr, %const_ptr: !llvm.ptr<4>) {
  nvvm.prefetch tensormap, %gen_ptr : !llvm.ptr
  nvvm.prefetch tensormap, %const_ptr: !llvm.ptr<4>
  nvvm.prefetch tensormap in_param_space, %gen_ptr : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @prefetch_L1(%arg0: !llvm.ptr, %arg1: !llvm.ptr<5>, %arg2: !llvm.ptr<1>) {
    nvvm.prefetch level = L1, %arg0 : !llvm.ptr
    nvvm.prefetch level = L1, %arg1 : !llvm.ptr<5>
    nvvm.prefetch level = L1, %arg2 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @prefetch_L2(%arg0: !llvm.ptr, %arg1: !llvm.ptr<5>, %arg2: !llvm.ptr<1>) {
    nvvm.prefetch level = L2, %arg0 : !llvm.ptr
    nvvm.prefetch level = L2, %arg1 : !llvm.ptr<5>
    nvvm.prefetch level = L2, %arg2 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @prefetch_L2_eviction_priority(%arg0: !llvm.ptr<1>) {
    nvvm.prefetch level = L2, evict_priority = evict_last, %arg0 : !llvm.ptr<1>
    nvvm.prefetch level = L2, evict_priority = evict_normal, %arg0 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @prefetch_L1_uniform(%arg0: !llvm.ptr) {
    nvvm.prefetch level = L1 uniform, %arg0 : !llvm.ptr
    llvm.return
  }
  llvm.func @prefetch_tensormap(%arg0: !llvm.ptr, %arg1: !llvm.ptr<4>) {
    nvvm.prefetch tensormap, %arg0 : !llvm.ptr
    nvvm.prefetch tensormap, %arg1 : !llvm.ptr<4>
    nvvm.prefetch tensormap in_param_space, %arg0 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<5>, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "prefetch_L1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr, %arg8: !llvm.ptr<5>, %arg9: !llvm.ptr<1>):
    "nvvm.prefetch"(%arg7) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg8) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr<5>) -> ()
    "nvvm.prefetch"(%arg9) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<5>, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "prefetch_L2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr, %arg5: !llvm.ptr<5>, %arg6: !llvm.ptr<1>):
    "nvvm.prefetch"(%arg4) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg5) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr<5>) -> ()
    "nvvm.prefetch"(%arg6) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "prefetch_L2_eviction_priority", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<1>):
    "nvvm.prefetch"(%arg3) <{cacheLevel = #nvvm<prefetch_cache_level L2>, evictPriority = #nvvm<cache_eviction_priority evict_last>}> : (!llvm.ptr<1>) -> ()
    "nvvm.prefetch"(%arg3) <{cacheLevel = #nvvm<prefetch_cache_level L2>, evictPriority = #nvvm<cache_eviction_priority evict_normal>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "prefetch_L1_uniform", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr):
    "nvvm.prefetch"(%arg2) <{cacheLevel = #nvvm<prefetch_cache_level L1>, uniform}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<4>)>, linkage = #llvm.linkage<external>, sym_name = "prefetch_tensormap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<4>):
    "nvvm.prefetch"(%arg0) <{tensormap}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg1) <{tensormap}> : (!llvm.ptr<4>) -> ()
    "nvvm.prefetch"(%arg0) <{in_param_space, tensormap}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

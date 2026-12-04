#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Attribute;
use alloc::string::ToString;

/// `acc.gpu_shared_memory`: GPU workgroup (shared) memory allocation in a compute region
///
/// Represents a GPU workgroup-memory allocation in a compute region.
/// The result is a typed `memref` view into a byte slab which is later
/// replaced by `memref.view` into a dynamic shared-memory blob at the
/// byte offset within the workgroup allocation.
///
/// Each operation occupies a distinct slot in that collective allocation.
/// `static_upper_bound_bytes` is the conservative byte-size upper bound for
/// the slot. `dynamic_sizes` supply values for dynamic memref result
/// dimensions. The in-kernel layout of the slot is given by
/// `static_upper_bound_bytes` and `dynamic_sizes`.
///
/// Optional `dynamic_shared_memory_scaling_bytes` and
/// `dynamic_shared_memory_fixed_bytes` parameterize
/// `dynamic_shared_memory_size` when the slot footprint depends on launch
/// geometry. They must be specified together. When present:
///
///   dynamic_shared_memory_size =
///       dynamic_shared_memory_scaling_bytes * W
///       + dynamic_shared_memory_fixed_bytes
///
/// where `W` is the launch width that scales the allocation.
///
/// This linear model arises for `acc.cache` regions with dynamic bounds: one
/// cache dimension grows with the thread-parallel launch width, while
/// `dynamic_shared_memory_fixed_bytes` covers bytes that do not scale (for
/// example overlap cells at cache tile boundaries so threads can read
/// neighboring source elements without extra global memory traffic).
/// For a 1D dynamic cache with stencil extent `E`:
///
///   dynamic_shared_memory_fixed_bytes =
///       (E - 1) * dynamic_shared_memory_scaling_bytes
///
/// ```text
/// Global array:  ... | a | b | c | d | e | f | ...
///                       [---- cached tile ----]
/// Thread 0 primary:     a       (reads neighbor b)
/// Thread 1 primary:         b   (reads neighbors a, c)
/// ...
/// Scaling portion:  dynamic_shared_memory_scaling_bytes * W
/// Fixed portion:    dynamic_shared_memory_fixed_bytes  ((E - 1) cells)
/// ```
///
/// The scaling attributes affect only `dynamic_shared_memory_size`, not
/// the slot layout. For purely static allocations both are omitted and
/// `dynamic_shared_memory_size` is the sum of aligned
/// `static_upper_bound_bytes` across all slots.
///
/// Example:
///
/// ```mlir
/// %sz = arith.constant 128 : index
/// %cache = acc.gpu_shared_memory(%sz)
///     {num_copies = 1 : i64,
///      static_upper_bound_bytes = 1560 : i64,
///      dynamic_shared_memory_scaling_bytes = 12 : i64,
///      dynamic_shared_memory_fixed_bytes = 24 : i64}
///     : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
/// ```
#[mlir::op(
    "acc.gpu_shared_memory",
    format = "(`(` $dynamic_sizes^ `)`)? attr-dict `:` functional-type($dynamic_sizes, $result)",
    results(result),
    effects(alloc(result = 0)),
    ods(
        "num_copies" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "static_upper_bound_bytes" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "dynamic_shared_memory_scaling_bytes" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "dynamic_shared_memory_fixed_bytes" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    types("dynamic_sizes" = Tp::Index),
    verifier
)]
pub struct GPUSharedMemoryOp<'a> {
    #[slot(dynamic_sizes_ty)]
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(int = "i64")]
    pub num_copies: Attribute<'a>,
    #[attr(int = "i64")]
    pub static_upper_bound_bytes: Attribute<'a>,
    #[attr(int = "i64")]
    pub dynamic_shared_memory_scaling_bytes: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub dynamic_shared_memory_fixed_bytes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GPUSharedMemoryOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let int = |n: &str| match crate::op::prop(op, n) {
                Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                _ => None,
            };
            if int("num_copies").is_some_and(|k| k <= 0) {
                return Err("num_copies must be positive".into());
            }
            if int("static_upper_bound_bytes").is_some_and(|k| k <= 0) {
                return Err("static_upper_bound_bytes must be positive".into());
            }
            if crate::op::has_crate::Op::prop(self, "dynamic_shared_memory_scaling_bytes").as_ref() != crate::op::has_crate::Op::prop(self, "dynamic_shared_memory_fixed_bytes").as_ref() {
                return Err("dynamic_shared_memory_scaling_bytes and dynamic_shared_memory_fixed_bytes must both be present or both be absent".into());
            }
            if let Some(crate::Type::Shaped(s)) = __outputs.first()
                && !s.extras.iter().any(|a| a.to_string().replace(' ', "") == "#gpu.address_space<workgroup>")
            {
                return Err("result memref must use #gpu.address_space<workgroup>".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gpu_shared_memory_accept_0 {
            input: r#"func.func @gpu_shared_memory_worker_copies() {
  %sm = acc.gpu_shared_memory()
      {num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64}
      : () -> memref<8xf32, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @gpu_shared_memory_worker_copies() {
    %0 = acc.gpu_shared_memory {num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64} : () -> memref<8xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "gpu_shared_memory_worker_copies"}> ({
    %0 = "acc.gpu_shared_memory"() <{num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64}> : () -> memref<8xf32, #gpu.address_space<workgroup>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_shared_memory_accept_1 {
            input: r#"func.func @gpu_shared_memory_static() {
  %c1024 = arith.constant 1024 : index
  %sm = acc.gpu_shared_memory(%c1024)
      {num_copies = 1 : i64, static_upper_bound_bytes = 4096 : i64}
      : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @gpu_shared_memory_static() {
    %c1024 = arith.constant 1024 : index
    %0 = acc.gpu_shared_memory(%c1024) {num_copies = 1 : i64, static_upper_bound_bytes = 4096 : i64} : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "gpu_shared_memory_static"}> ({
    %0 = "arith.constant"() <{value = 1024 : index}> : () -> index
    %1 = "acc.gpu_shared_memory"(%0) <{num_copies = 1 : i64, static_upper_bound_bytes = 4096 : i64}> : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_shared_memory_accept_2 {
            input: r#"func.func @gpu_shared_memory_runtime_sized() {
  %c128 = arith.constant 128 : index
  %sm = acc.gpu_shared_memory(%c128)
      {num_copies = 1 : i64,
       static_upper_bound_bytes = 1560 : i64,
       dynamic_shared_memory_scaling_bytes = 12 : i64,
       dynamic_shared_memory_fixed_bytes = 24 : i64}
      : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @gpu_shared_memory_runtime_sized() {
    %c128 = arith.constant 128 : index
    %0 = acc.gpu_shared_memory(%c128) {dynamic_shared_memory_fixed_bytes = 24 : i64, dynamic_shared_memory_scaling_bytes = 12 : i64, num_copies = 1 : i64, static_upper_bound_bytes = 1560 : i64} : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "gpu_shared_memory_runtime_sized"}> ({
    %0 = "arith.constant"() <{value = 128 : index}> : () -> index
    %1 = "acc.gpu_shared_memory"(%0) <{dynamic_shared_memory_fixed_bytes = 24 : i64, dynamic_shared_memory_scaling_bytes = 12 : i64, num_copies = 1 : i64, static_upper_bound_bytes = 1560 : i64}> : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gpu_shared_memory_reject_verify_3 {
            input: r#"func.func @gpu_shared_memory_non_workgroup_memref() {
  %sm = acc.gpu_shared_memory()
      {num_copies = 1 : i64, static_upper_bound_bytes = 512 : i64}
      : () -> memref<8xf32>
  return
}
"#,
            error: r#"'acc.gpu_shared_memory' op result memref must use #gpu.address_space<workgroup>"#,
        }
        reject_verify gpu_shared_memory_reject_verify_4 {
            input: r#"func.func @gpu_shared_memory_zero_num_copies() {
  %sm = acc.gpu_shared_memory()
      {num_copies = 0 : i64, static_upper_bound_bytes = 512 : i64}
      : () -> memref<8xf32, #gpu.address_space<workgroup>>
  return
}
"#,
            error: r#"'acc.gpu_shared_memory' op num_copies must be positive"#,
        }
    }
}

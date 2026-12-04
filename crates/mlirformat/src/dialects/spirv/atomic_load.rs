#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicLoad`: Atomically load through Pointer using the given Semantics.
///
/// All subparts of the value that is loaded are read atomically with respect
/// to all other atomic accesses to it within Scope.
///
/// Result Type must be a scalar of integer type or floating-point type.
///
/// The type of the value pointed to by Pointer must be the same as Result
/// Type.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicLoad <Workgroup> <Acquire> %pointer :
///                       !spirv.ptr<i32, Workgroup>
/// ```
#[mlir::op(
    "spirv.AtomicLoad",
    format = "$memory_scope $semantics $pointer attr-dict `:` type($pointer)",
    results(result),
    ods(
        "memory_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&[
                "CrossDevice",
                "Device",
                "Workgroup",
                "Subgroup",
                "Invocation",
                "QueueFamily",
                "ShaderCallKHR"
            ])
        ),
        "semantics" = C::Dialect("spirv.memory_semantics")
    ),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches("`result` type matches pointee type of `pointer`" = With(
        "pointer",
        "result",
        Xf::SpirvPointee
    ))
)]
pub struct AtomicLoadOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomicload_accept_0 {
            input: r#"func.func @atomic_load(%ptr : !spirv.ptr<i32, Workgroup>) -> i32 {
  %0 = spirv.AtomicLoad <Workgroup> <Acquire> %ptr : !spirv.ptr<i32, Workgroup>
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @atomic_load(%arg0: !spirv.ptr<i32, Workgroup>) -> i32 {
    %0 = spirv.AtomicLoad <Workgroup> <Acquire> %arg0 : !spirv.ptr<i32, Workgroup>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>) -> i32, sym_name = "atomic_load"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, Workgroup>):
    %0 = "spirv.AtomicLoad"(%arg0) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomicload_accept_1 {
            input: r#"func.func @atomic_load_float(%ptr : !spirv.ptr<f32, StorageBuffer>) -> f32 {
  %0 = spirv.AtomicLoad <Device> <None> %ptr : !spirv.ptr<f32, StorageBuffer>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @atomic_load_float(%arg0: !spirv.ptr<f32, StorageBuffer>) -> f32 {
    %0 = spirv.AtomicLoad <Device> <None> %arg0 : !spirv.ptr<f32, StorageBuffer>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, StorageBuffer>) -> f32, sym_name = "atomic_load_float"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, StorageBuffer>):
    %0 = "spirv.AtomicLoad"(%arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<f32, StorageBuffer>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomicload_reject_verify_2 {
            input: r#"func.func @atomic_load_mismatch(%ptr : !spirv.ptr<i32, Workgroup>) -> i64 {
  %0 = "spirv.AtomicLoad"(%ptr) {memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Acquire>} : (!spirv.ptr<i32, Workgroup>) -> (i64)
  return %0 : i64
}
"#,
            error: r#"'spirv.AtomicLoad' op failed to verify that `result` type matches pointee type of `pointer`"#,
        }
    }
}

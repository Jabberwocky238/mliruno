#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicStore`: Atomically store through Pointer using the given Semantics.
///
/// All subparts of Value are written atomically with respect to all other
/// atomic accesses to it within Scope.
///
/// The type of the value pointed to by Pointer must be the same as the type
/// of Value, and must be a scalar of integer type or floating-point type.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.AtomicStore <Workgroup> <Release> %pointer, %value :
///                   !spirv.ptr<i32, Workgroup>
/// ```
#[mlir::op(
    "spirv.AtomicStore",
    format = "$memory_scope $semantics $pointer `,` $value attr-dict `:` type($pointer)",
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
        "value" = Tp::Or(&[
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
    matches("`value` type matches pointee type of `pointer`" = With(
        "pointer",
        "value",
        Xf::SpirvPointee
    ))
)]
pub struct AtomicStoreOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomicstore_accept_0 {
            input: r#"func.func @atomic_store(%ptr : !spirv.ptr<i32, Workgroup>, %value : i32) {
  spirv.AtomicStore <Workgroup> <Release> %ptr, %value : !spirv.ptr<i32, Workgroup>
  return
}
"#,
            custom: r#"module {
  func.func @atomic_store(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32) {
    spirv.AtomicStore <Workgroup> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32) -> (), sym_name = "atomic_store"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32):
    "spirv.AtomicStore"(%arg0, %arg1) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomicstore_accept_1 {
            input: r#"func.func @atomic_store_float(%ptr : !spirv.ptr<f32, StorageBuffer>, %value : f32) {
  spirv.AtomicStore <Device> <None> %ptr, %value : !spirv.ptr<f32, StorageBuffer>
  return
}
"#,
            custom: r#"module {
  func.func @atomic_store_float(%arg0: !spirv.ptr<f32, StorageBuffer>, %arg1: f32) {
    spirv.AtomicStore <Device> <None> %arg0, %arg1 : !spirv.ptr<f32, StorageBuffer>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, StorageBuffer>, f32) -> (), sym_name = "atomic_store_float"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, StorageBuffer>, %arg1: f32):
    "spirv.AtomicStore"(%arg0, %arg1) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<f32, StorageBuffer>, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomicstore_reject_verify_2 {
            input: r#"func.func @atomic_store_mismatch(%ptr : !spirv.ptr<i32, Workgroup>, %value : i64) {
  "spirv.AtomicStore"(%ptr, %value) {memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>} : (!spirv.ptr<i32, Workgroup>, i64) -> ()
  return
}
"#,
            error: r#"'spirv.AtomicStore' op failed to verify that `value` type matches pointee type of `pointer`"#,
        }
    }
}

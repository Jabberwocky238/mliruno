#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.AtomicFAdd`: TBD
///
/// <!-- End of AutoGen section -->
///
/// Perform the following steps atomically with respect to any other atomic
/// accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value by float addition of Original Value and Value, and
///
/// 3) store the New Value back through Pointer.
///
/// The instruction's result is the Original Value.
///
/// Result Type must be a floating-point type scalar.
///
/// The type of Value must be the same as Result Type. The type of the value
/// pointed to by Pointer must be the same as Result Type.
///
/// Memory must be a valid memory Scope.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.EXT.AtomicFAdd <Device> <None> %pointer, %value :
///                        !spirv.ptr<f32, StorageBuffer>
/// ```
#[mlir::op(
    "spirv.EXT.AtomicFAdd",
    format = "$memory_scope $semantics $pointer `,` $value attr-dict `:` type($pointer)",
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
        "value" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches(
        "`result` type matches pointee type of `pointer`" = With(
            "pointer",
            "result",
            Xf::SpirvPointee
        ),
        "`value` type matches pointee type of `pointer`" = With(
            "pointer",
            "value",
            Xf::SpirvPointee
        )
    )
)]
pub struct EXTAtomicFAddOp<'a> {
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
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ext_atomicfadd_accept_0 {
            input: r#"func.func @atomic_fadd(%ptr : !spirv.ptr<f32, StorageBuffer>, %value : f32) -> f32 {
  %0 = spirv.EXT.AtomicFAdd <Device> <None> %ptr, %value : !spirv.ptr<f32, StorageBuffer>
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @atomic_fadd(%arg0: !spirv.ptr<f32, StorageBuffer>, %arg1: f32) -> f32 {
    %0 = spirv.EXT.AtomicFAdd <Device> <None> %arg0, %arg1 : !spirv.ptr<f32, StorageBuffer>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, StorageBuffer>, f32) -> f32, sym_name = "atomic_fadd"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, StorageBuffer>, %arg1: f32):
    %0 = "spirv.EXT.AtomicFAdd"(%arg0, %arg1) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<f32, StorageBuffer>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ext_atomicfadd_reject_verify_1 {
            input: r#"func.func @atomic_bf16_fadd(%ptr : !spirv.ptr<bf16, StorageBuffer>, %value : bf16) -> bf16 {
  %0 = spirv.EXT.AtomicFAdd <Device> <None> %ptr, %value : !spirv.ptr<bf16, StorageBuffer>
  return %0 : bf16
}
"#,
            error: r#"'spirv.EXT.AtomicFAdd' op operand #1 must be 16/32/64-bit float, but got 'bf16'"#,
        }
        reject_verify ext_atomicfadd_reject_verify_2 {
            input: r#"func.func @atomic_fadd(%ptr : !spirv.ptr<f32, StorageBuffer>, %value : f64) -> f64 {
  %0 = "spirv.EXT.AtomicFAdd"(%ptr, %value) {memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<f32, StorageBuffer>, f64) -> (f64)
  return %0 : f64
}
"#,
            error: r#"'spirv.EXT.AtomicFAdd' op failed to verify that `result` type matches pointee type of `pointer`"#,
        }
    }
}

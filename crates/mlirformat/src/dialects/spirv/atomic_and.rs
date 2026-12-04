#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicAnd`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value by the bitwise AND of Original Value and Value, and
///
/// 3) store the New Value back through Pointer.
///
/// The instruction’s result is the Original Value.
///
/// Result Type must be an integer type scalar.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.
///
/// Memory must be a valid memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicAnd <Device> <None> %pointer, %value :
///                    !spirv.ptr<i32, StorageBuffer>
/// ```
#[mlir::op(
    "spirv.AtomicAnd",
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
    kinds(
        operands = [
            K::Any,
            K::Integer
        ],
        results = [K::Integer]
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
            )
        ]),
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
            )
        ])
    ),
    matches(
        "`value` type matches pointee type of `pointer`" = With(
            "pointer",
            "value",
            Xf::SpirvPointee
        ),
        "`result` type matches pointee type of `pointer`" = With(
            "pointer",
            "result",
            Xf::SpirvPointee
        )
    )
)]
pub struct AtomicAndOp<'a> {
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
        accept atomicand_accept_0 {
            input: r#"func.func @atomic_and(%ptr : !spirv.ptr<i32, StorageBuffer>, %value : i32) -> i32 {
  %0 = spirv.AtomicAnd <Device> <None> %ptr, %value : !spirv.ptr<i32, StorageBuffer>
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @atomic_and(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) -> i32 {
    %0 = spirv.AtomicAnd <Device> <None> %arg0, %arg1 : !spirv.ptr<i32, StorageBuffer>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> i32, sym_name = "atomic_and"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32):
    %0 = "spirv.AtomicAnd"(%arg0, %arg1) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomicand_reject_verify_1 {
            input: r#"func.func @atomic_and(%ptr : !spirv.ptr<f32, StorageBuffer>, %value : i32) -> i32 {
  %0 = "spirv.AtomicAnd"(%ptr, %value) {memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<f32, StorageBuffer>, i32) -> (i32)
  return %0 : i32
}
"#,
            error: r#"'spirv.AtomicAnd' op failed to verify that `value` type matches pointee type of `pointer`"#,
        }
        reject_verify atomicand_reject_verify_2 {
            input: r#"func.func @atomic_and(%ptr : !spirv.ptr<i32, StorageBuffer>, %value : i64) -> i64 {
  %0 = "spirv.AtomicAnd"(%ptr, %value) {memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<i32, StorageBuffer>, i64) -> (i64)
  return %0 : i64
}
"#,
            error: r#"'spirv.AtomicAnd' op failed to verify that `value` type matches pointee type of `pointer`"#,
        }
    }
}

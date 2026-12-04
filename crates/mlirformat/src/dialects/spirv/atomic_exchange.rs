#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicExchange`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value from copying Value, and
///
/// 3) store the New Value back through Pointer.
///
/// The instruction's result is the Original Value.
///
/// Result Type must be a scalar of integer type or floating-point type.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicExchange <Workgroup> <Acquire> %pointer, %value,
///                         : !spirv.ptr<i32, WorkGroup>
/// ```
#[mlir::op(
    "spirv.AtomicExchange",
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
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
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
pub struct AtomicExchangeOp<'a> {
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
        accept atomicexchange_accept_0 {
            input: r#"func.func @atomic_exchange(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32) -> i32 {
  %0 = spirv.AtomicExchange <Workgroup> <Release> %ptr, %value: !spirv.ptr<i32, Workgroup>
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @atomic_exchange(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32) -> i32 {
    %0 = spirv.AtomicExchange <Workgroup> <Release> %arg0, %arg1 : !spirv.ptr<i32, Workgroup>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32) -> i32, sym_name = "atomic_exchange"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32):
    %0 = "spirv.AtomicExchange"(%arg0, %arg1) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<Release>}> : (!spirv.ptr<i32, Workgroup>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomicexchange_reject_verify_1 {
            input: r#"func.func @atomic_exchange_bf16(%ptr: !spirv.ptr<bf16, Workgroup>, %value: bf16) -> bf16 {
  %0 = spirv.AtomicExchange <Workgroup> <Release> %ptr, %value : !spirv.ptr<bf16, Workgroup>
  return %0: bf16
}
"#,
            error: r#"'spirv.AtomicExchange' op operand #1 must be 8/16/32/64-bit integer or 16/32/64-bit float, but got 'bf16'"#,
        }
        reject_verify atomicexchange_reject_verify_2 {
            input: r#"func.func @atomic_exchange_float8(%ptr: !spirv.ptr<f8E4M3FN, Workgroup>, %value: f8E4M3FN) -> f8E4M3FN {
  %0 = spirv.AtomicExchange <Workgroup> <Release> %ptr, %value : !spirv.ptr<f8E4M3FN, Workgroup>
  return %0: f8E4M3FN
}
"#,
            error: r#"'spirv.AtomicExchange' op operand #1 must be 8/16/32/64-bit integer or 16/32/64-bit float, but got 'f8E4M3FN'"#,
        }
    }
}

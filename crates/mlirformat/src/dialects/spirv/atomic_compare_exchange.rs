#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicCompareExchange`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value from Value only if Original Value equals Comparator,
/// and
///
/// 3) store the New Value back through Pointer'only if 'Original Value
/// equaled Comparator.
///
/// The instruction's result is the Original Value.
///
/// Result Type must be an integer type scalar.
///
/// Use Equal for the memory semantics of this instruction when Value and
/// Original Value compare equal.
///
/// Use Unequal for the memory semantics of this instruction when Value and
/// Original Value compare unequal. Unequal must not be set to Release or
/// Acquire and Release. In addition, Unequal cannot be set to a stronger
/// memory-order then Equal.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.  This type
/// must also match the type of Comparator.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```text
/// %0 = spirv.AtomicCompareExchange <Workgroup> <Acquire> <None>
///                                 %pointer, %value, %comparator
///                                 : !spirv.ptr<i32, WorkGroup>
/// ```
#[mlir::op(
    "spirv.AtomicCompareExchange",
    format = "$memory_scope $equal_semantics $unequal_semantics $pointer `,` $value `,` $comparator attr-dict `:` type($pointer)",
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
        "equal_semantics" = C::Dialect("spirv.memory_semantics"),
        "unequal_semantics" = C::Dialect("spirv.memory_semantics")
    ),
    kinds(
        operands = [
            K::Any,
            K::Integer,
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
        "comparator" = Tp::Or(&[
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
        "`result` type matches pointee type of `pointer`" = With(
            "pointer",
            "result",
            Xf::SpirvPointee
        ),
        "`value` type matches pointee type of `pointer`" = With(
            "pointer",
            "value",
            Xf::SpirvPointee
        ),
        "`comparator` type matches pointee type of `pointer`" = With(
            "pointer",
            "comparator",
            Xf::SpirvPointee
        )
    )
)]
pub struct AtomicCompareExchangeOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(comparator_ty)]
    pub comparator: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub equal_semantics: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub unequal_semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub value_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub comparator_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomiccompareexchange_accept_0 {
            input: r#"func.func @atomic_compare_exchange(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i32) -> i32 {
  %0 = spirv.AtomicCompareExchange <Workgroup> <Release> <Acquire> %ptr, %value, %comparator: !spirv.ptr<i32, Workgroup>
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @atomic_compare_exchange(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.AtomicCompareExchange <Workgroup> <Release> <Acquire> %arg0, %arg1, %arg2 : !spirv.ptr<i32, Workgroup>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32, sym_name = "atomic_compare_exchange"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32):
    %0 = "spirv.AtomicCompareExchange"(%arg0, %arg1, %arg2) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomiccompareexchange_reject_verify_1 {
            input: r#"func.func @atomic_compare_exchange(%ptr: !spirv.ptr<i32, Workgroup>, %value: i64, %comparator: i32) -> i32 {
  %0 = "spirv.AtomicCompareExchange"(%ptr, %value, %comparator) {memory_scope = #spirv.scope<Workgroup>, equal_semantics = #spirv.memory_semantics<AcquireRelease>, unequal_semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<i32, Workgroup>, i64, i32) -> (i32)
  return %0: i32
}
"#,
            error: r#"'spirv.AtomicCompareExchange' op failed to verify that `value` type matches pointee type of `pointer`"#,
        }
        reject_verify atomiccompareexchange_reject_verify_2 {
            input: r#"func.func @atomic_compare_exchange(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i16) -> i32 {
  %0 = "spirv.AtomicCompareExchange"(%ptr, %value, %comparator) {memory_scope = #spirv.scope<Workgroup>, equal_semantics = #spirv.memory_semantics<AcquireRelease>, unequal_semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<i32, Workgroup>, i32, i16) -> (i32)
  return %0: i32
}
"#,
            error: r#"'spirv.AtomicCompareExchange' op failed to verify that `comparator` type matches pointee type of `pointer`"#,
        }
    }
}

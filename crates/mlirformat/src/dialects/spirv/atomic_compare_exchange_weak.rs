#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicCompareExchangeWeak`: Deprecated (use OpAtomicCompareExchange).
///
/// Has the same semantics as OpAtomicCompareExchange.
///
/// Memory must be a valid memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Acquire> <None>
///                                    %pointer, %value, %comparator
///                                    : !spirv.ptr<i32, WorkGroup>
/// ```
#[mlir::op(
    "spirv.AtomicCompareExchangeWeak",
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
pub struct AtomicCompareExchangeWeakOp<'a> {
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
        accept atomiccompareexchangeweak_accept_0 {
            input: r#"func.func @atomic_compare_exchange_weak(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i32) -> i32 {
  %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %ptr, %value, %comparator: !spirv.ptr<i32, Workgroup>
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @atomic_compare_exchange_weak(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Release> <Acquire> %arg0, %arg1, %arg2 : !spirv.ptr<i32, Workgroup>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32, sym_name = "atomic_compare_exchange_weak"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, Workgroup>, %arg1: i32, %arg2: i32):
    %0 = "spirv.AtomicCompareExchangeWeak"(%arg0, %arg1, %arg2) <{equal_semantics = #spirv.memory_semantics<Release>, memory_scope = #spirv.scope<Workgroup>, unequal_semantics = #spirv.memory_semantics<Acquire>}> : (!spirv.ptr<i32, Workgroup>, i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify atomiccompareexchangeweak_reject_verify_1 {
            input: r#"func.func @atomic_compare_exchange_weak(%ptr: !spirv.ptr<i32, Workgroup>, %value: i64, %comparator: i32) -> i32 {
  %0 = "spirv.AtomicCompareExchangeWeak"(%ptr, %value, %comparator) {memory_scope = #spirv.scope<Workgroup>, equal_semantics = #spirv.memory_semantics<AcquireRelease>, unequal_semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<i32, Workgroup>, i64, i32) -> (i32)
  return %0: i32
}
"#,
            error: r#"'spirv.AtomicCompareExchangeWeak' op failed to verify that `value` type matches pointee type of `pointer`"#,
        }
        reject_verify atomiccompareexchangeweak_reject_verify_2 {
            input: r#"func.func @atomic_compare_exchange_weak(%ptr: !spirv.ptr<i32, Workgroup>, %value: i32, %comparator: i16) -> i32 {
  %0 = "spirv.AtomicCompareExchangeWeak"(%ptr, %value, %comparator) {memory_scope = #spirv.scope<Workgroup>, equal_semantics = #spirv.memory_semantics<AcquireRelease>, unequal_semantics = #spirv.memory_semantics<AcquireRelease>} : (!spirv.ptr<i32, Workgroup>, i32, i16) -> (i32)
  return %0: i32
}
"#,
            error: r#"'spirv.AtomicCompareExchangeWeak' op failed to verify that `comparator` type matches pointee type of `pointer`"#,
        }
    }
}

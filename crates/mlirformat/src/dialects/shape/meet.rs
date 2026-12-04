#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.meet`: Returns the least general shape or size of its operands
///
/// An operation that computes the least general shape or dim of input operands.
/// This effectively asserts that corresponding static dimensions are equal.
/// The behavior is to match each element of the shape/size and propagate the
/// most restrictive information, returning an invalid shape if there are
/// contradictory requirements. E.g., using pseudo code
///
/// ```text
/// shape.meet([*], [*]) -> [*]
/// shape.meet([*], [1, ?]) -> [1, ?]
/// shape.meet([1, 2], [1, ?]) -> [1, 2]
/// shape.meet([*], [1, 2]) -> [1, 2]
/// shape.meet([], []) -> []
/// shape.meet([], [*]) -> []
/// shape.meet([], [?, ?]) -> [invalid]
/// shape.meet([1, ?], [2, ?, ?]) -> [invalid]
/// ```
///
/// `shape.meet` also allows specifying an optional error string, that may be
/// used to return an error to the user upon mismatch of dimensions.
///
/// ```mlir
/// %c = shape.meet %a, %b, error="<reason>" : !shape.shape, !shape.shape -> !shape.shape
/// ```
#[mlir::op(
    "shape.meet",
    format = "$arg0 `,` $arg1 (`,` `error` `=` $error^)? attr-dict `:` type($arg0) `,` type($arg1) `->` type($result)",
    results(result),
    traits(IsCommutative),
    ods("error" = C::Str),
    types(
        "arg0" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index,
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "arg1" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index,
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Index,
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ])
    )
)]
pub struct MeetOp<'a> {
    #[slot(arg0_ty)]
    pub arg0: ValueId,
    #[slot(arg1_ty)]
    pub arg1: ValueId,
    pub error: Option<Attribute<'a>>,
    pub arg0_ty: Type<'a>,
    pub arg1_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept meet_accept_0 {
            input: r#"func.func @func1(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
  %1 = shape.shape_of %arg1 : !shape.value_shape -> !shape.shape
  %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
  return %2 : !shape.shape
}
func.func @func(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
  %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
  %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
  %2 = call @func1(%arg0, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
  return %2 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @func1(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.shape_of %arg1 : !shape.value_shape -> !shape.shape
    %2 = shape.meet %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
  func.func @func(%arg0: !shape.value_shape, %arg1: !shape.value_shape) -> !shape.shape {
    %0 = shape.shape_of %arg0 : !shape.value_shape -> !shape.shape
    %1 = shape.with_shape %arg1, %0 : !shape.value_shape, !shape.shape
    %2 = call @func1(%arg0, %1) : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    return %2 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "func1"}> ({
  ^bb0(%arg2: !shape.value_shape, %arg3: !shape.value_shape):
    %3 = "shape.shape_of"(%arg2) : (!shape.value_shape) -> !shape.shape
    %4 = "shape.shape_of"(%arg3) : (!shape.value_shape) -> !shape.shape
    %5 = "shape.meet"(%3, %4) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%5) : (!shape.shape) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!shape.value_shape, !shape.value_shape) -> !shape.shape, sym_name = "func"}> ({
  ^bb0(%arg0: !shape.value_shape, %arg1: !shape.value_shape):
    %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
    %1 = "shape.with_shape"(%arg1, %0) : (!shape.value_shape, !shape.shape) -> !shape.value_shape
    %2 = "func.call"(%arg0, %1) <{callee = @func1}> : (!shape.value_shape, !shape.value_shape) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept meet_cover_0 {
            input: r#"func.func @size_upper_bounded_by_constant(%a: !shape.size) -> !shape.size {
  %0 = shape.const_size 5
  %1 = shape.max %a, %0 : !shape.size, !shape.size -> !shape.size
  %2 = shape.meet %0, %1, error="exceeded element-wise upper bound" :
    !shape.size, !shape.size -> !shape.size
  return %2 : !shape.size
}
"#,
            custom: r#"module {
  func.func @size_upper_bounded_by_constant(%arg0: !shape.size) -> !shape.size {
    %c5 = shape.const_size 5
    %0 = shape.max %arg0, %c5 : !shape.size, !shape.size -> !shape.size
    %1 = shape.meet %c5, %0, error = "exceeded element-wise upper bound" : !shape.size, !shape.size -> !shape.size
    return %1 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.size) -> !shape.size, sym_name = "size_upper_bounded_by_constant"}> ({
  ^bb0(%arg0: !shape.size):
    %0 = "shape.const_size"() <{value = 5 : index}> : () -> !shape.size
    %1 = "shape.max"(%arg0, %0) : (!shape.size, !shape.size) -> !shape.size
    %2 = "shape.meet"(%0, %1) <{error = "exceeded element-wise upper bound"}> : (!shape.size, !shape.size) -> !shape.size
    "func.return"(%2) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.step`: A linear sequence of values from 0 to N
///
/// A `step` operation produces a 1-D vector representing a linear sequence from
/// 0 to N-1, where N is the number of elements in the `result` vector.
///
/// The result element type must be `index` or a signless integer of at least 8
/// bits. If the sequence value exceeds the allowed limit for the element type
/// then the result for that lane is truncated.
///
/// Supports fixed-width and scalable vectors.
///
/// Examples:
///
/// ```mlir
/// %0 = vector.step : vector<4xindex>   // [0, 1, 2, 3]
/// %1 = vector.step : vector<4xi32>     // [0, 1, 2, 3]
/// %2 = vector.step : vector<258xi8>    // [0, 1, .., 255, 0, 1]
/// %3 = vector.step : vector<[4]xindex> // [0, 1, .., <vscale * 4 - 1>]
/// ```
#[mlir::op(
    "vector.step",
    format = "attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types("result" = Tp::And(&[
        Tp::Vector,
        Tp::Rank(
            Cmp::Ge,
            1
        ),
        Tp::Rank(
            Cmp::Eq,
            1
        )
    ]))
)]
pub struct StepOp<'a> {
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept step_accept_0 {
            input: r#"func.func @step() -> vector<4xindex> {
  %0 = vector.step : vector<4xindex>
  return %0 : vector<4xindex>
}
"#,
            custom: r#"module {
  func.func @step() -> vector<4xindex> {
    %0 = vector.step : vector<4xindex>
    return %0 : vector<4xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<4xindex>, sym_name = "step"}> ({
    %0 = "vector.step"() : () -> vector<4xindex>
    "func.return"(%0) : (vector<4xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept step_accept_1 {
            input: r#"func.func @step_size1() -> vector<1xindex> {
  %0 = vector.step : vector<1xindex>
  return %0 : vector<1xindex>
}
"#,
            custom: r#"module {
  func.func @step_size1() -> vector<1xindex> {
    %0 = vector.step : vector<1xindex>
    return %0 : vector<1xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<1xindex>, sym_name = "step_size1"}> ({
    %0 = "vector.step"() : () -> vector<1xindex>
    "func.return"(%0) : (vector<1xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept step_accept_2 {
            input: r#"func.func @vector_step() -> vector<32xindex> {
    %0 = vector.step : vector<32xindex>
    return %0 : vector<32xindex>
}
"#,
            custom: r#"module {
  func.func @vector_step() -> vector<32xindex> {
    %0 = vector.step : vector<32xindex>
    return %0 : vector<32xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<32xindex>, sym_name = "vector_step"}> ({
    %0 = "vector.step"() : () -> vector<32xindex>
    "func.return"(%0) : (vector<32xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

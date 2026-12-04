#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.constant_mask`: creates a constant vector mask
///
/// Creates and returns a vector mask where elements of the result vector
/// are set to '0' or '1', based on whether the element indices are contained
/// within a hyper-rectangular region specified by the 'mask_dim_sizes'
/// array attribute argument. Each element of the 'mask_dim_sizes' array,
/// specifies an exclusive upper bound [0, mask-dim-size-element-value)
/// for a unique dimension in the vector result. The conjunction of the ranges
/// define a hyper-rectangular region within which elements values are set to 1
/// (otherwise element values are set to 0). Each value of 'mask_dim_sizes' must
/// be non-negative and not greater than the size of the corresponding vector
/// dimension (as opposed to vector.create_mask which allows this). Sizes that
/// correspond to scalable dimensions are implicitly multiplied by vscale,
/// though currently only zero (none set) or the size of the dim/vscale
/// (all set) are supported.
///
/// Example:
///
/// ```mlir
/// // create a constant vector mask of size 4x3xi1 with elements in range
/// // 0 <= row <= 2 and 0 <= col <= 1 are set to 1 (others to 0).
/// %1 = vector.constant_mask [3, 2] : vector<4x3xi1>
///
/// print %1
///               columns
///             0    1    2
///           |------------
///         0 | 1    1    0
///   rows  1 | 1    1    0
///         2 | 1    1    0
///         3 | 0    0    0
/// ```
#[mlir::op(
    "vector.constant_mask",
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mask_dim_sizes" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(results = [K::Vector])
)]
pub struct ConstantMaskOp<'a> {
    #[attr(dense = "i64")]
    pub mask_dim_sizes: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_mask_accept_0 {
            input: r#"func.func @constant_mask_0d_f() -> vector<i1> {
  %0 = vector.constant_mask [0] : vector<i1>
  return %0 : vector<i1>
}
"#,
            custom: r#"module {
  func.func @constant_mask_0d_f() -> vector<i1> {
    %0 = vector.constant_mask [0] : vector<i1>
    return %0 : vector<i1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<i1>, sym_name = "constant_mask_0d_f"}> ({
    %0 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<i1>
    "func.return"(%0) : (vector<i1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_mask_accept_1 {
            input: r#"func.func @constant_mask_0d_t() -> vector<i1> {
  %0 = vector.constant_mask [1] : vector<i1>
  return %0 : vector<i1>
}
"#,
            custom: r#"module {
  func.func @constant_mask_0d_t() -> vector<i1> {
    %0 = vector.constant_mask [1] : vector<i1>
    return %0 : vector<i1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<i1>, sym_name = "constant_mask_0d_t"}> ({
    %0 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1>}> : () -> vector<i1>
    "func.return"(%0) : (vector<i1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_mask_accept_2 {
            input: r#"func.func @constant_mask_1d() -> vector<8xi1> {
  %0 = vector.constant_mask [4] : vector<8xi1>
  return %0 : vector<8xi1>
}
"#,
            custom: r#"module {
  func.func @constant_mask_1d() -> vector<8xi1> {
    %0 = vector.constant_mask [4] : vector<8xi1>
    return %0 : vector<8xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> vector<8xi1>, sym_name = "constant_mask_1d"}> ({
    %0 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 4>}> : () -> vector<8xi1>
    "func.return"(%0) : (vector<8xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

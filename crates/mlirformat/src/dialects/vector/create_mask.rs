#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.create_mask`: creates a vector mask
///
/// Creates and returns a vector mask where elements of the result vector
/// are set to '0' or '1', based on whether the element indices are contained
/// within a hyper-rectangular region specified by the operands. Specifically,
/// each operand specifies a range [0, operand-value) for a unique dimension in
/// the vector result. The conjunction of the operand ranges define a
/// hyper-rectangular region within which elements values are set to 1
/// (otherwise element values are set to 0). If operand-value is negative, it is
/// treated as if it were zero, and if it is greater than the corresponding
/// dimension size, it is treated as if it were equal to the dimension size.
///
/// Example:
///
/// ```mlir
/// // create a vector mask of size 4x3xi1 where elements in range
/// // 0 <= row <= 2 and 0 <= col <= 1 are set to 1 (others to 0).
/// %1 = vector.create_mask %c3, %c2 : vector<4x3xi1>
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
    "vector.create_mask",
    verifier,
    format = "$mask_dim_sizes attr-dict `:` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Vector]),
    types("mask_dim_sizes" = Tp::Index)
)]
pub struct CreateMaskOp<'a> {
    #[slot(mask_dim_sizes_ty)]
    pub mask_dim_sizes: Vec<ValueId>,
    #[dtype(is = index)]
    pub mask_dim_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CreateMaskOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if ssa.operands(op).len() != 1
                && ssa.results(op).first().is_some_and(|r| matches!(ssa.value_type(*r), crate::Type::Shaped(s) if s.shape.as_ref().is_some_and(|d| d.is_empty())))
            {
                return Err("must specify exactly one operand for 0-D create_mask".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_mask_accept_0 {
            input: r#"func.func @create_mask_0d(%num_elems : index) -> vector<i1> {
  %v = vector.create_mask %num_elems : vector<i1>
  return %v: vector<i1>
}
"#,
            custom: r#"module {
  func.func @create_mask_0d(%arg0: index) -> vector<i1> {
    %0 = vector.create_mask %arg0 : vector<i1>
    return %0 : vector<i1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<i1>, sym_name = "create_mask_0d"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.create_mask"(%arg0) : (index) -> vector<i1>
    "func.return"(%0) : (vector<i1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_mask_accept_1 {
            input: r#"func.func @create_mask_1d(%num_elems : index) -> vector<4xi1> {
  %v = vector.create_mask %num_elems : vector<4xi1>
  return %v: vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @create_mask_1d(%arg0: index) -> vector<4xi1> {
    %0 = vector.create_mask %arg0 : vector<4xi1>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<4xi1>, sym_name = "create_mask_1d"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.create_mask"(%arg0) : (index) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept create_mask_accept_2 {
            input: r#"func.func @create_mask_1d_scalable(%num_elems : index) -> vector<[4]xi1> {
  %v = vector.create_mask %num_elems : vector<[4]xi1>
  return %v: vector<[4]xi1>
}
"#,
            custom: r#"module {
  func.func @create_mask_1d_scalable(%arg0: index) -> vector<[4]xi1> {
    %0 = vector.create_mask %arg0 : vector<[4]xi1>
    return %0 : vector<[4]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[4]xi1>, sym_name = "create_mask_1d_scalable"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.create_mask"(%arg0) : (index) -> vector<[4]xi1>
    "func.return"(%0) : (vector<[4]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify create_mask_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<i1>, sym_name = "create_mask_0d"}> ({
  ^bb0(%arg0: index):
    %0 = "vector.create_mask"() : () -> vector<i1>
    "func.return"(%0) : (vector<i1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.create_mask' op must specify exactly one operand for 0-D create_mask"#,
        }
    }
}

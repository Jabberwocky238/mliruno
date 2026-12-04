#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.convert_to_svbool`: Convert a SVE predicate type to a svbool type
///
/// Converts SVE predicate types (or vectors of predicate types, e.g.
/// `vector<4x[4]xi1>`) to svbool types. Note: Only the trailing dimension can
/// be scalable.
///
/// Example 1: Convert a 1-D SVE predicate to a svbool mask.
/// ```mlir
/// %source = vector.create_mask %dim_size : vector<[4]xi1>
/// %result = arm_sve.convert_to_svbool %source : vector<[4]xi1>
/// // => Results in vector<[16]xi1>
/// ```
///
/// Example 2: Convert a 2-D mask of SVE predicates to a svbool mask.
/// ```mlir
/// %source = vector.create_mask %c2, %dim_size : vector<2x[2]xi1>
/// %result = arm_sve.convert_to_svbool %source : vector<2x[2]xi1>
/// // => Results in vector<2x[16]xi1>
/// ```
///
/// ---
///
/// A `svbool` is the smallest SVE predicate type that has a in-memory
/// representation (and maps to a full predicate register). In MLIR `svbool` is
/// represented as `vector<[16]xi1>`. Smaller SVE predicate types
/// (`vector<[1|2|4|8]xi1>`) must be converted to a `svbool` before they can be
/// stored.
#[mlir::op(
    "arm_sve.convert_to_svbool",
    verifier,
    format = "$source attr-dict `:` type($source)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct ConvertToSvboolOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(svbool = source_ty)]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for ConvertToSvboolOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let ins: alloc::vec::Vec<&crate::Type<'_>> = ssa.operands(op).iter().map(|x| ssa.value_type(*x)).collect();
            let outs: alloc::vec::Vec<&crate::Type<'_>> = ssa.results(op).iter().map(|x| ssa.value_type(*x)).collect();
            let bad = ins.first().filter(|t| !sve_mask(t, &[16, 8, 4, 2, 1])).or_else(|| outs.first().filter(|t| !sve_mask(t, &[16])));
            if let Some(t) = bad {
                return Err(alloc::format!("'{t}' is not a mask of the op's sizes"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_to_svbool_accept_0 {
            input: r#"func.func @convert_1d_mask_to_svbool(%mask: vector<[4]xi1>) -> vector<[16]xi1>
{
  %svbool = arm_sve.convert_to_svbool %mask : vector<[4]xi1>
  return %svbool : vector<[16]xi1>
}
"#,
            custom: r#"module {
  func.func @convert_1d_mask_to_svbool(%arg0: vector<[4]xi1>) -> vector<[16]xi1> {
    %0 = arm_sve.convert_to_svbool %arg0 : vector<[4]xi1>
    return %0 : vector<[16]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi1>) -> vector<[16]xi1>, sym_name = "convert_1d_mask_to_svbool"}> ({
  ^bb0(%arg0: vector<[4]xi1>):
    %0 = "arm_sve.convert_to_svbool"(%arg0) : (vector<[4]xi1>) -> vector<[16]xi1>
    "func.return"(%0) : (vector<[16]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_to_svbool_accept_1 {
            input: r#"func.func @convert_2d_mask_to_svbool(%mask: vector<2x[8]xi1>) -> vector<2x[16]xi1>
{
  %svbool = arm_sve.convert_to_svbool %mask : vector<2x[8]xi1>
  return %svbool : vector<2x[16]xi1>
}
"#,
            custom: r#"module {
  func.func @convert_2d_mask_to_svbool(%arg0: vector<2x[8]xi1>) -> vector<2x[16]xi1> {
    %0 = arm_sve.convert_to_svbool %arg0 : vector<2x[8]xi1>
    return %0 : vector<2x[16]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x[8]xi1>) -> vector<2x[16]xi1>, sym_name = "convert_2d_mask_to_svbool"}> ({
  ^bb0(%arg0: vector<2x[8]xi1>):
    %0 = "arm_sve.convert_to_svbool"(%arg0) : (vector<2x[8]xi1>) -> vector<2x[16]xi1>
    "func.return"(%0) : (vector<2x[16]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convert_to_svbool_accept_2 {
            input: r#"func.func @arm_sve_convert_to_svbool(%a: vector<[1]xi1>,
                                     %b: vector<[2]xi1>,
                                     %c: vector<[4]xi1>,
                                     %d: vector<[8]xi1>,
                                     %e: vector<2x3x[1]xi1>,
                                     %f: vector<4x[2]xi1>,
                                     %g: vector<1x1x1x2x[4]xi1>,
                                     %h: vector<100x[8]xi1>) {
  %1 = arm_sve.convert_to_svbool %a : vector<[1]xi1>

  %2 = arm_sve.convert_to_svbool %b : vector<[2]xi1>

  %3 = arm_sve.convert_to_svbool %c : vector<[4]xi1>

  %4 = arm_sve.convert_to_svbool %d : vector<[8]xi1>

  %5 = arm_sve.convert_to_svbool %e : vector<2x3x[1]xi1>

  %6 = arm_sve.convert_to_svbool %f : vector<4x[2]xi1>

  %7 = arm_sve.convert_to_svbool %g : vector<1x1x1x2x[4]xi1>

  %8 = arm_sve.convert_to_svbool %h : vector<100x[8]xi1>

  return
}
"#,
            custom: r#"module {
  func.func @arm_sve_convert_to_svbool(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<2x3x[1]xi1>, %arg5: vector<4x[2]xi1>, %arg6: vector<1x1x1x2x[4]xi1>, %arg7: vector<100x[8]xi1>) {
    %0 = arm_sve.convert_to_svbool %arg0 : vector<[1]xi1>
    %1 = arm_sve.convert_to_svbool %arg1 : vector<[2]xi1>
    %2 = arm_sve.convert_to_svbool %arg2 : vector<[4]xi1>
    %3 = arm_sve.convert_to_svbool %arg3 : vector<[8]xi1>
    %4 = arm_sve.convert_to_svbool %arg4 : vector<2x3x[1]xi1>
    %5 = arm_sve.convert_to_svbool %arg5 : vector<4x[2]xi1>
    %6 = arm_sve.convert_to_svbool %arg6 : vector<1x1x1x2x[4]xi1>
    %7 = arm_sve.convert_to_svbool %arg7 : vector<100x[8]xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<2x3x[1]xi1>, vector<4x[2]xi1>, vector<1x1x1x2x[4]xi1>, vector<100x[8]xi1>) -> (), sym_name = "arm_sve_convert_to_svbool"}> ({
  ^bb0(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<2x3x[1]xi1>, %arg5: vector<4x[2]xi1>, %arg6: vector<1x1x1x2x[4]xi1>, %arg7: vector<100x[8]xi1>):
    %0 = "arm_sve.convert_to_svbool"(%arg0) : (vector<[1]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.convert_to_svbool"(%arg1) : (vector<[2]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.convert_to_svbool"(%arg2) : (vector<[4]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.convert_to_svbool"(%arg3) : (vector<[8]xi1>) -> vector<[16]xi1>
    %4 = "arm_sve.convert_to_svbool"(%arg4) : (vector<2x3x[1]xi1>) -> vector<2x3x[16]xi1>
    %5 = "arm_sve.convert_to_svbool"(%arg5) : (vector<4x[2]xi1>) -> vector<4x[16]xi1>
    %6 = "arm_sve.convert_to_svbool"(%arg6) : (vector<1x1x1x2x[4]xi1>) -> vector<1x1x1x2x[16]xi1>
    %7 = "arm_sve.convert_to_svbool"(%arg7) : (vector<100x[8]xi1>) -> vector<100x[16]xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

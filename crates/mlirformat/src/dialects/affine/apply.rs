#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Affine as Rules;

#[doc = "`affine.apply #map(%i)[%n]`: the map applied to its operands."]
#[mlir::op(
    "affine.apply",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types("mapOperands" = Tp::Index),
    verifier
)]
pub struct Apply<'a> {
    #[slot(operands_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    pub map: Attribute<'a>,
    #[dtype(name = "mapOperands_ty", is = index)]
    pub operands_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Apply<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let alias = |n: &str| p.alias(n).map(String::from);
        match dims_of(&self.map, &alias, self.map_operands.len()) {
            Some(dims) => {
                p.op_name(Self::spec().name)?;
                write_call(p, &self.map, &self.map_operands, dims)?;
                p.attr_dict("", &self.attrs, &[])
            }
            None => self.print_generic(p),
        }
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Apply<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Apply<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let map = p.attr()?;
        let map_operands = read_call(p)?;
        let (__map_operands, __map, __operands_ty, __result, __attrs, __loc,) = (map_operands, map, Type::Index, Type::Index, p.opt_dict()?, p.opt_loc()?,);
        let op = Apply { map: __map, ..Default::default() };
        let state = Apply::state(p, ApplyParts { map_operands: __map_operands, operands_ty: __operands_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for Apply<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some(m) = Rules::map(v, op, "map")
                && m.dims + m.syms != v.ssa().operands(op).len()
            {
                return Err("operand count and affine map dimension and symbol count must match".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_accept_0 {
            input: r#"func.func @semiaffine_modulo(%arg0: index) -> index {
  %a = affine.apply affine_map<()[s0] -> (s0 mod 2 + (s0 floordiv 2) * s0)> ()[%arg0]
  return %a : index
}
"#,
            custom: r#"#map = affine_map<()[s0] -> (s0 mod 2 + (s0 floordiv 2) * s0)>
module {
  func.func @semiaffine_modulo(%arg0: index) -> index {
    %0 = affine.apply #map()[%arg0]
    return %0 : index
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (s0 mod 2 + (s0 floordiv 2) * s0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "semiaffine_modulo"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.apply"(%arg0) <{map = #map}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_accept_1 {
            input: r#"func.func @affine.apply(%N : index) -> index {
  %v = affine.apply affine_map<(d0, d1) -> (d0 + d1 + 1)>(%N, %N)
  %res = arith.addi %v, %v : index
  return %res: index
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0 + d1 + 1)>
module {
  func.func @affine.apply(%arg0: index) -> index {
    %0 = affine.apply #map(%arg0, %arg0)
    %1 = arith.addi %0, %0 : index
    return %1 : index
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0 + d1 + 1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "affine.apply"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.apply"(%arg0, %arg0) <{map = #map}> : (index, index) -> index
    %1 = "arith.addi"(%0, %0) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_accept_2 {
            input: r#"func.func @partial_fold_map(%arg1: index, %arg2: index) -> index {
  %c42 = arith.constant 42 : index
  %2 = affine.apply affine_map<(d0, d1) -> (d0 - d1)> (%arg1, %c42)
  return %2 : index
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0 - d1)>
module {
  func.func @partial_fold_map(%arg0: index, %arg1: index) -> index {
    %c42 = arith.constant 42 : index
    %0 = affine.apply #map(%arg0, %c42)
    return %0 : index
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0 - d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> index, sym_name = "partial_fold_map"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 42 : index}> : () -> index
    %1 = "affine.apply"(%arg0, %0) <{map = #map}> : (index, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify apply_reject_verify_3 {
            input: r#"func.func @affine_apply_operand_non_index(%arg0 : i32) {
  %0 = "affine.apply"(%arg0) {map = affine_map<(d0) -> (d0)>} : (i32) -> (index)
  return
}
"#,
            error: r#"'affine.apply' op operand #0 must be variadic of index, but got 'i32'"#,
        }
        reject_verify apply_reject_verify_4 {
            input: r#"func.func @affine_apply_resul_non_index(%arg0 : index) {
  %0 = "affine.apply"(%arg0) {map = affine_map<(d0) -> (d0)>} : (index) -> (i32)
  return
}
"#,
            error: r#"'affine.apply' op result #0 must be index, but got 'i32'"#,
        }
        reject_verify apply_cover_0 {
            input: r#"#map = affine_map<()[s0] -> (s0 mod 2 + (s0 floordiv 2) * s0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "semiaffine_modulo"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.apply"() <{map = #map}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'affine.apply' op operand count and affine map dimension and symbol count must match"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for Apply<'a> {}

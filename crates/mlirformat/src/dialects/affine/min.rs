#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Affine as Rules;

#[doc = "`affine.min #map(%i)[%n]`: the least of the map's results."]
#[mlir::op(
    "affine.min",
    custom,
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Index]),
    types("operands" = Tp::Index),
    verifier
)]
pub struct Min<'a> {
    #[slot(operands_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    pub map: Attribute<'a>,
    #[dtype(name = "mapOperands_ty", is = index)]
    pub operands_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Min<'_> {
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
impl<'a> crate::Print<'a> for Min<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Min<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let map = p.attr()?;
        let map_operands = read_call(p)?;
        let (__map_operands, __map, __operands_ty, __result, __attrs, __loc,) = (map_operands, map, Type::Index, Type::Index, p.opt_dict()?, p.opt_loc()?,);
        let op = Min { map: __map, ..Default::default() };
        let state = Min::state(p, MinParts { map_operands: __map_operands, operands_ty: __operands_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for Min<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if Rules::map(v, op, "map").is_some_and(|m| m.results == 0) {
                return Err("affine map expect at least one result".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept min_accept_0 {
            input: r#"func.func @min.oneval(%arg0: index) -> index {
  %min = affine.min affine_map<()[s0] -> (s0)> ()[%arg0]
  return %min: index
}
"#,
            custom: r#"#map = affine_map<()[s0] -> (s0)>
module {
  func.func @min.oneval(%arg0: index) -> index {
    %0 = affine.min #map()[%arg0]
    return %0 : index
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (s0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> index, sym_name = "min.oneval"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.min"(%arg0) <{map = #map}> : (index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept min_accept_1 {
            input: r#"func.func @deduplicate_affine_min_expressions(%i0: index, %i1: index) -> index {
  %0 = affine.min affine_map<()[s0, s1] -> (s0 + s1, s0 * s1, s1 + s0, s0 * s1)> ()[%i0, %i1]
  return %0: index
}
"#,
            custom: r#"#map = affine_map<()[s0, s1] -> (s0 + s1, s0 * s1, s0 + s1, s0 * s1)>
module {
  func.func @deduplicate_affine_min_expressions(%arg0: index, %arg1: index) -> index {
    %0 = affine.min #map()[%arg0, %arg1]
    return %0 : index
  }
}

"#,
            generic: r#"#map = affine_map<()[s0, s1] -> (s0 + s1, s0 * s1, s0 + s1, s0 * s1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> index, sym_name = "deduplicate_affine_min_expressions"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "affine.min"(%arg0, %arg1) <{map = #map}> : (index, index) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept min_accept_2 {
            input: r#"func.func @canonicalize_single_min_max(%i0: index, %i1: index) -> (index, index) {
  %0 = affine.min affine_map<()[s0] -> (s0 + 16)> ()[%i0]

  %1 = affine.min affine_map<()[s0] -> (s0 * 4)> ()[%i1]

  return %0, %1: index, index
}
"#,
            custom: r#"#map = affine_map<()[s0] -> (s0 + 16)>
#map1 = affine_map<()[s0] -> (s0 * 4)>
module {
  func.func @canonicalize_single_min_max(%arg0: index, %arg1: index) -> (index, index) {
    %0 = affine.min #map()[%arg0]
    %1 = affine.min #map1()[%arg1]
    return %0, %1 : index, index
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (s0 + 16)>
#map1 = affine_map<()[s0] -> (s0 * 4)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (index, index), sym_name = "canonicalize_single_min_max"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "affine.min"(%arg0) <{map = #map}> : (index) -> index
    %1 = "affine.min"(%arg1) <{map = #map1}> : (index) -> index
    "func.return"(%0, %1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify min_reject_verify_3 {
            input: r#"func.func @affine_min() {
  %0 = affine.min affine_map<() -> ()> ()
  return
}
"#,
            error: r#"'affine.min' op affine map expect at least one result"#,
        }
        reject_verify min_reject_verify_4 {
            input: r#"func.func @affine_min(%arg0 : index) {
  %0 = affine.min affine_map<(d0) -> ()> (%arg0)
  return
}
"#,
            error: r#"'affine.min' op affine map expect at least one result"#,
        }
        accept min_cover_0 {
            input: r#"func.func @affine_min(%arg0 : index, %arg1 : index, %arg2 : index) {
  %0 = affine.min affine_map<(d0)[s0] -> (1000, d0 + 512, s0)> (%arg0)[%arg1]
  %1 = affine.min affine_map<(d0, d1)[s0] -> (d0 - d1, s0 + 512)> (%arg0, %arg1)[%arg2]
  %2 = affine.min affine_map<()[s0, s1] -> (s0 - s1, 11)> ()[%arg1, %arg2]
  %3 = affine.min affine_map<()[] -> (77, 78, 79)> ()[]
  return
}
"#,
            custom: r#"#map = affine_map<(d0)[s0] -> (1000, d0 + 512, s0)>
#map1 = affine_map<(d0, d1)[s0] -> (d0 - d1, s0 + 512)>
#map2 = affine_map<()[s0, s1] -> (s0 - s1, 11)>
#map3 = affine_map<() -> (77, 78, 79)>
module {
  func.func @affine_min(%arg0: index, %arg1: index, %arg2: index) {
    %0 = affine.min #map(%arg0)[%arg1]
    %1 = affine.min #map1(%arg0, %arg1)[%arg2]
    %2 = affine.min #map2()[%arg1, %arg2]
    %3 = affine.min #map3()
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0)[s0] -> (1000, d0 + 512, s0)>
#map1 = affine_map<(d0, d1)[s0] -> (d0 - d1, s0 + 512)>
#map2 = affine_map<()[s0, s1] -> (s0 - s1, 11)>
#map3 = affine_map<() -> (77, 78, 79)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "affine_min"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    %0 = "affine.min"(%arg0, %arg1) <{map = #map}> : (index, index) -> index
    %1 = "affine.min"(%arg0, %arg1, %arg2) <{map = #map1}> : (index, index, index) -> index
    %2 = "affine.min"(%arg1, %arg2) <{map = #map2}> : (index, index) -> index
    %3 = "affine.min"() <{map = #map3}> : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for Min<'a> {}

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.contract`。"]
#[mlir::op("linalg.contract", custom, results(result_tensors), traits(AttrSizedOperandSegments, ConditionallySpeculatable, HasRecursiveMemoryEffects, LinalgOp, SingleBlock, SingleBlockImplicitTerminator = Yield), effects(custom), ods("cast" = C::DialectCases("linalg.type_fn", Pick::OneOf(&["cast_signed", "cast_unsigned"]))))]
pub struct Contract<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub indexing_maps: Option<Attribute<'a>>,
    pub cast: Option<Attribute<'a>>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for Contract<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(maps) =
            &self.indexing_maps else { return self.print_generic(p) };
        let shown =
            Maps::Always == Maps::Always ||
                !Contraction::is_default(p, maps, &[]);
        p.op_name(Self::spec().name)?;
        if shown { write!(p, " indexing_maps = {maps}")?; }
        Named::print(p, &[("cast", self.cast.as_ref())], &self.attrs,
                (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &["indexing_maps"])?;
        p.loc(&self.loc)
    }
}

impl Parse for Contract<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let given =
            if p.eat_kw("indexing_maps") {
                p.expect("=")?;
                Some(p.attr()?)
            } else { None };
        let Some(indexing_maps) =
            given.or_else(||
                    Contraction::defaults(&[])) else {
                return p.err("linalg.contract: expected \'indexing_maps\' attribute");
            };
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let cast = n.take("cast");
        let Some(region) =
            n.region(p, &all, &[("cast", "cast_signed")],
                &Contraction::body(true)) else {
                return p.err("linalg.contract: the region builder cannot build a body for these types");
            };
        let op =
            Contract {
                inputs: n.inputs,
                outputs: n.outputs,
                indexing_maps: Some(indexing_maps),
                cast,
                region,
                inputs_ty: n.inputs_ty,
                outputs_ty: n.outputs_ty,
                result_tensors: n.results,
                attrs: n.attrs,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept contract_accept_0 {
            input: r#"#accessAB = affine_map<(d0) -> (d0)>
#accessC = affine_map<(d0) -> ()>
func.func @contract_dot(
    %A: memref<9xf32>, %B: memref<9xf32>, %C: memref<f32>) {
  linalg.contract
      indexing_maps = [#accessAB, #accessAB, #accessC]
      ins(%A, %B : memref<9xf32>, memref<9xf32>)
      outs(%C: memref<f32>)
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
module {
  func.func @contract_dot(%arg0: memref<9xf32>, %arg1: memref<9xf32>, %arg2: memref<f32>) {
    linalg.contract indexing_maps = [#map, #map, #map1] ins(%arg0, %arg1 : memref<9xf32>, memref<9xf32>) outs(%arg2 : memref<f32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<9xf32>, memref<9xf32>, memref<f32>) -> (), sym_name = "contract_dot"}> ({
  ^bb0(%arg0: memref<9xf32>, %arg1: memref<9xf32>, %arg2: memref<f32>):
    "linalg.contract"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map1], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<9xf32>, memref<9xf32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept contract_accept_1 {
            input: r#"#accessAB = affine_map<(d0, d1, d2) -> (d2)>
#accessC = affine_map<(d0, d1, d2) -> (d0, d1)>
func.func @contract_matmul_bcast_a_b(
    %A: memref<5xf32>, %B: memref<5xf32>, %C: memref<3x7xf32>) {
  linalg.contract
      indexing_maps = [#accessAB, #accessAB, #accessC]
      ins(%A, %B : memref<5xf32>, memref<5xf32>)
      outs(%C: memref<3x7xf32>)
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  func.func @contract_matmul_bcast_a_b(%arg0: memref<5xf32>, %arg1: memref<5xf32>, %arg2: memref<3x7xf32>) {
    linalg.contract indexing_maps = [#map, #map, #map1] ins(%arg0, %arg1 : memref<5xf32>, memref<5xf32>) outs(%arg2 : memref<3x7xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<5xf32>, memref<5xf32>, memref<3x7xf32>) -> (), sym_name = "contract_matmul_bcast_a_b"}> ({
  ^bb0(%arg0: memref<5xf32>, %arg1: memref<5xf32>, %arg2: memref<3x7xf32>):
    "linalg.contract"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map1], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<5xf32>, memref<5xf32>, memref<3x7xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept contract_accept_2 {
            input: r#"func.func @contract_matmul_bcast_a_b(
    %A: memref<5xf32>, %B: memref<5xf32>, %C: memref<3x7xf32>) {
  linalg.contract
      indexing_maps = [affine_map<(d0, d1, d2) -> (d2)>,
                       affine_map<(d0, d1, d2) -> (d2)>,
                       affine_map<(d0, d1, d2) -> (d0, d1)>]
      ins(%A, %B : memref<5xf32>, memref<5xf32>)
      outs(%C: memref<3x7xf32>)
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  func.func @contract_matmul_bcast_a_b(%arg0: memref<5xf32>, %arg1: memref<5xf32>, %arg2: memref<3x7xf32>) {
    linalg.contract indexing_maps = [#map, #map, #map1] ins(%arg0, %arg1 : memref<5xf32>, memref<5xf32>) outs(%arg2 : memref<3x7xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<5xf32>, memref<5xf32>, memref<3x7xf32>) -> (), sym_name = "contract_matmul_bcast_a_b"}> ({
  ^bb0(%arg0: memref<5xf32>, %arg1: memref<5xf32>, %arg2: memref<3x7xf32>):
    "linalg.contract"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map, #map1], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<5xf32>, memref<5xf32>, memref<3x7xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

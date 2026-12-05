#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.matmul`。"]
#[mlir::op(
    "linalg.matmul",
    verifier,
    custom,
    results(result_tensors),
    traits(
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        LinalgOp,
        SingleBlock,
        SingleBlockImplicitTerminator = Yield
    ),
    effects(custom),
    ods("cast" = C::DialectCases(
        "linalg.type_fn",
        Pick::OneOf(&[
            "cast_signed",
            "cast_unsigned"
        ])
    )),
    types(
        "inputs" = Tp::Not(&Tp::Token),
        "outputs" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result_tensors" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct Matmul<'a> {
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

impl<'a> crate::Print<'a> for Matmul<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Matmul::parts(p.ssa(), op);
        // no `indexing_maps`: the defaults, as MLIR's `getDefaultIndexingMaps` gives them
        let shown = self.indexing_maps.as_ref().filter(|maps| !Contraction::is_default(p, maps,
                        &["(d0, d1, d2) -> (d0, d2)", "(d0, d1, d2) -> (d2, d1)",
                                    "(d0, d1, d2) -> (d0, d1)"]));
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if let Some(maps) = shown { write!(p, " indexing_maps = {maps}")?; }
        Named::print(p, &[("cast", self.cast.as_ref())], &p.attributes(op),
                (&parts.inputs, &parts.inputs_ty),
                (&parts.outputs, &parts.outputs_ty), &parts.result_tensors,
                &["indexing_maps"])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Matmul<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let given =
            if p.eat_kw("indexing_maps") {
                p.expect("=")?;
                Some(p.attr()?)
            } else { None };
        let Some(indexing_maps) =
            given.or_else(||
                    Contraction::defaults(&["(d0, d1, d2) -> (d0, d2)",
                                    "(d0, d1, d2) -> (d2, d1)",
                                    "(d0, d1, d2) -> (d0, d1)"])) else {
                return p.err("linalg.matmul: expected \'indexing_maps\' attribute");
            };
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let cast = n.take("cast");
        let Some(region) =
            n.region(p, &all, &[("cast", "cast_signed")],
                &Contraction::body(true)) else {
                return p.err("linalg.matmul: the region builder cannot build a body for these types");
            };
        let (__inputs, __outputs, __indexing_maps, __cast, __region, __inputs_ty, __outputs_ty, __result_tensors, __attrs, __loc,) = (n.inputs, n.outputs, Some(indexing_maps), cast, region, n.inputs_ty, n.outputs_ty, n.results, n.attrs, p.opt_loc()?,);
        let op = Matmul { indexing_maps: __indexing_maps, cast: __cast, ..Default::default() };
        let state = Matmul::state(MatmulParts { inputs: __inputs, outputs: __outputs, region: __region, inputs_ty: __inputs_ty, outputs_ty: __outputs_ty, result_tensors: __result_tensors }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for Matmul<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::structured(ssa, op, false, false)?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Matmul<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> Matmul<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        use alloc::vec;
        super::_indexing::Indexing::new(ssa, op, super::_indexing::explicit_or(ssa, op, || vec![super::_indexing::map(3, &[0, 2]), super::_indexing::map(3, &[2, 1]), super::_indexing::map(3, &[0, 1])]))
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Matmul<'a> {
    fn get_indexing_maps<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Attribute<'a> {
        self.indexing(ssa, op).attr()
    }

    fn get_indexing_maps_array<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<mlircontext::AffineMap> {
        self.indexing(ssa, op).maps()
    }

    fn get_matching_indexing_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, op_operand: crate::Operand) -> mlircontext::AffineMap {
        self.indexing(ssa, op).matching(op_operand)
    }

    fn get_loops_to_shapes_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> mlircontext::AffineMap {
        self.indexing(ssa, op).loops_to_shapes()
    }

    fn get_shapes_to_loops_map<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> mlircontext::AffineMap {
        self.indexing(ssa, op).shapes_to_loops()
    }

    fn get_static_operand_shape<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, op_operand: crate::Operand) -> alloc::vec::Vec<i64> {
        self.indexing(ssa, op).static_operand_shape(op_operand)
    }

    fn get_static_loop_ranges<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<i64> {
        self.indexing(ssa, op).static_loop_ranges()
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for Matmul<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for Matmul<'a> {
    /// `getGenericEffectsImpl` (LinalgOps.cpp): its memref inputs read; its memref inits written, read where its payload uses them
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::structured_effects(ssa, op, &crate::DestinationStyleOpInterface::get_dps_inits_mutable(self, ssa, op).into_iter().map(|(_, i)| i).collect::<alloc::vec::Vec<_>>(), false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept matmul_accept_0 {
            input: r#"func.func @matmul_to_matvec(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>) {
    linalg.matmul ins(%arg0, %arg1: memref<?x?xf32>, memref<?x1xf32>) outs(%arg2: memref<?x1xf32>)
    return
}
"#,
            custom: r#"module {
  func.func @matmul_to_matvec(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>) {
    linalg.matmul ins(%arg0, %arg1 : memref<?x?xf32>, memref<?x1xf32>) outs(%arg2 : memref<?x1xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> (), sym_name = "matmul_to_matvec"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>):
    "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept matmul_accept_1 {
            input: r#"func.func @generalize_matmul_buffer(%A : memref<16x8xf32>, %B: memref<8x32xf32>, %C: memref<16x32xf32>) {
  linalg.matmul ins(%A, %B: memref<16x8xf32>, memref<8x32xf32>)
               outs(%C: memref<16x32xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_matmul_buffer(%arg0: memref<16x8xf32>, %arg1: memref<8x32xf32>, %arg2: memref<16x32xf32>) {
    linalg.matmul ins(%arg0, %arg1 : memref<16x8xf32>, memref<8x32xf32>) outs(%arg2 : memref<16x32xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<16x8xf32>, memref<8x32xf32>, memref<16x32xf32>) -> (), sym_name = "generalize_matmul_buffer"}> ({
  ^bb0(%arg0: memref<16x8xf32>, %arg1: memref<8x32xf32>, %arg2: memref<16x32xf32>):
    "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<16x8xf32>, memref<8x32xf32>, memref<16x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept matmul_accept_2 {
            input: r#"func.func @matmul_bool(%A: tensor<?x?xi1>, %B: tensor<?x?xi1>,
    %Out: tensor<?x?xi1>) -> tensor<?x?xi1> {
  %0 = linalg.matmul
    ins(%A, %B : tensor<?x?xi1>, tensor<?x?xi1>)
    outs(%Out : tensor<?x?xi1>) -> tensor<?x?xi1>
  return %0 : tensor<?x?xi1>
}
"#,
            custom: r#"module {
  func.func @matmul_bool(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>) -> tensor<?x?xi1> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?xi1>) -> tensor<?x?xi1>
    return %0 : tensor<?x?xi1>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>, sym_name = "matmul_bool"}> ({
  ^bb0(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i1, %arg4: i1, %arg5: i1):
      %1 = "arith.andi"(%arg3, %arg4) : (i1, i1) -> i1
      %2 = "arith.ori"(%arg5, %1) : (i1, i1) -> i1
      "linalg.yield"(%2) : (i1) -> ()
    }) : (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>
    "func.return"(%0) : (tensor<?x?xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept matmul_cover_0 {
            input: r#"func.func @matmul_unsigned_cast(%A: tensor<16x8xi16>, %B: tensor<8x32xi64>,
    %Out: tensor<16x32xi32>) -> tensor<16x32xi32> {
  %0 = linalg.matmul {cast = #linalg.type_fn<cast_unsigned>}
    ins(%A, %B : tensor<16x8xi16>, tensor<8x32xi64>)
    outs(%Out : tensor<16x32xi32>) -> tensor<16x32xi32>
  return %0 : tensor<16x32xi32>
}
"#,
            custom: r#"module {
  func.func @matmul_unsigned_cast(%arg0: tensor<16x8xi16>, %arg1: tensor<8x32xi64>, %arg2: tensor<16x32xi32>) -> tensor<16x32xi32> {
    %0 = linalg.matmul {cast = #linalg.type_fn<cast_unsigned>} ins(%arg0, %arg1 : tensor<16x8xi16>, tensor<8x32xi64>) outs(%arg2 : tensor<16x32xi32>) -> tensor<16x32xi32>
    return %0 : tensor<16x32xi32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x8xi16>, tensor<8x32xi64>, tensor<16x32xi32>) -> tensor<16x32xi32>, sym_name = "matmul_unsigned_cast"}> ({
  ^bb0(%arg0: tensor<16x8xi16>, %arg1: tensor<8x32xi64>, %arg2: tensor<16x32xi32>):
    %0 = "linalg.matmul"(%arg0, %arg1, %arg2) <{cast = #linalg.type_fn<cast_unsigned>, indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: i16, %arg4: i64, %arg5: i32):
      %1 = "arith.extui"(%arg3) : (i16) -> i32
      %2 = "arith.trunci"(%arg4) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      %3 = "arith.muli"(%1, %2) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %4 = "arith.addi"(%arg5, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%4) : (i32) -> ()
    }) : (tensor<16x8xi16>, tensor<8x32xi64>, tensor<16x32xi32>) -> tensor<16x32xi32>
    "func.return"(%0) : (tensor<16x32xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept matmul_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> (), sym_name = "matmul_to_matvec"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>):
    "linalg.matmul"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @matmul_to_matvec(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>) {
    linalg.matmul ins(%arg0, %arg1 : memref<?x?xf32>, memref<?x1xf32>) outs(%arg2 : memref<?x1xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> (), sym_name = "matmul_to_matvec"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>):
    "linalg.matmul"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify matmul_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> (), sym_name = "matmul_to_matvec"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>):
    "linalg.matmul"(%arg2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<?x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.matmul' op expected the number of indexing_map (3) to be equal to the number of input/output operands (1)"#,
        }
        reject_verify matmul_cover_3 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, memref<?x1xf32>, memref<?x1xf32>) -> (), sym_name = "matmul_to_matvec"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: memref<?x1xf32>, %arg2: memref<?x1xf32>):
    "linalg.matmul"(%arg0, %arg1) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 0>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %0 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %1 = "arith.addf"(%arg5, %0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<?x?xf32>, memref<?x1xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.yield' op expected number of yield values (1) to match the number of inits / outs operands of the enclosing LinalgOp (0)"#,
        }
    }
}


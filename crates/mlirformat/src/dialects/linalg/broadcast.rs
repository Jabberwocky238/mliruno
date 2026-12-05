#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.broadcast`。"]
#[mlir::op(
    "linalg.broadcast",
    asm_name = "broadcasted",
    custom,
    results(result),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        LinalgOp,
        SingleBlock,
        SingleBlockImplicitTerminator = Yield
    ),
    effects(custom),
    ods("dimensions" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    types(
        "input" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "init" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct Broadcast<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(init_ty)]
    pub init: ValueId,
    #[attr(name = "dimensions")]
    pub dimensions: Attribute<'a>,
    pub region: RegionId,
    pub input_ty: Type<'a>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for Broadcast<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Broadcast::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        operands(p, "ins", &[parts.input],
                core::slice::from_ref(&parts.input_ty))?;
        operands(p, "outs", &[parts.init],
                core::slice::from_ref(&parts.init_ty))?;
        Dst::print_dense(p, "dimensions", &self.dimensions)?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Broadcast<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (Some((ins, ins_ty)), Some((outs, outs_ty))) =
            (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?,
                p.eat_kw("outs").then(||
                                Generic::operands(p)).transpose()?) else {
                return p.err("linalg.broadcast: ins(..) outs(..)");
            };
        let ([input], [input_ty], [init], [init_ty]) =
            (&ins[..], &ins_ty[..], &outs[..],
                &outs_ty[..]) else {
                return p.err("linalg.broadcast: one input, one init");
            };
        let dimensions = Dst::parse_dense(p, "dimensions")?;
        let attrs = p.opt_dict()?;
        let Some(region) =
            RegionBuilder::new(p, &[], &[],
                    &[input_ty.clone(), init_ty.clone()]).identity() else { return p.err("the body") };
        let (__input, __init, __dimensions, __region, __input_ty, __init_ty, __result, __attrs, __loc,) = (input.clone(), init.clone(), dimensions, region, input_ty.clone(), init_ty.clone(), Dst::results(&outs_ty), attrs, p.opt_loc()?,);
        let op = Broadcast { dimensions: __dimensions, ..Default::default() };
        let state = Broadcast::state(BroadcastParts { input: __input, init: __init, region: __region, input_ty: __input_ty, init_ty: __init_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Broadcast<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> Broadcast<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::broadcast_maps(ssa, op))
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Broadcast<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for Broadcast<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for Broadcast<'a> {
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
        accept broadcast_accept_0 {
            input: r#"func.func @broadcast_same_shape(%input: tensor<2x3xf32>, %init: tensor<2x3xf32>) -> tensor<2x3xf32> {
  %0 = linalg.broadcast ins(%input: tensor<2x3xf32>) outs(%init: tensor<2x3xf32>) dimensions = []
  return %0 : tensor<2x3xf32>
}
"#,
            custom: r#"module {
  func.func @broadcast_same_shape(%arg0: tensor<2x3xf32>, %arg1: tensor<2x3xf32>) -> tensor<2x3xf32> {
    %broadcasted = linalg.broadcast ins(%arg0 : tensor<2x3xf32>) outs(%arg1 : tensor<2x3xf32>) dimensions = [] 
    return %broadcasted : tensor<2x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x3xf32>, tensor<2x3xf32>) -> tensor<2x3xf32>, sym_name = "broadcast_same_shape"}> ({
  ^bb0(%arg0: tensor<2x3xf32>, %arg1: tensor<2x3xf32>):
    %0 = "linalg.broadcast"(%arg0, %arg1) <{dimensions = array<i64>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<2x3xf32>, tensor<2x3xf32>) -> tensor<2x3xf32>
    "func.return"(%0) : (tensor<2x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_accept_1 {
            input: r#"func.func @broadcast_memref(%input: memref<8x32xf32>,
                            %init: memref<8x16x32xf32>) {
  linalg.broadcast
      ins(%input:memref<8x32xf32>)
      outs(%init:memref<8x16x32xf32>)
      dimensions = [1]
  func.return
}
"#,
            custom: r#"module {
  func.func @broadcast_memref(%arg0: memref<8x32xf32>, %arg1: memref<8x16x32xf32>) {
    linalg.broadcast ins(%arg0 : memref<8x32xf32>) outs(%arg1 : memref<8x16x32xf32>) dimensions = [1] 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x32xf32>, memref<8x16x32xf32>) -> (), sym_name = "broadcast_memref"}> ({
  ^bb0(%arg0: memref<8x32xf32>, %arg1: memref<8x16x32xf32>):
    "linalg.broadcast"(%arg0, %arg1) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<8x32xf32>, memref<8x16x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_accept_2 {
            input: r#"func.func @broadcast(%input: tensor<8x32xf32>,
                     %init: tensor<8x16x32xf32>) -> tensor<8x16x32xf32> {
  %bcast = linalg.broadcast
      ins(%input:tensor<8x32xf32>)
      outs(%init:tensor<8x16x32xf32>)
      dimensions = [1]
  func.return %bcast : tensor<8x16x32xf32>
}
"#,
            custom: r#"module {
  func.func @broadcast(%arg0: tensor<8x32xf32>, %arg1: tensor<8x16x32xf32>) -> tensor<8x16x32xf32> {
    %broadcasted = linalg.broadcast ins(%arg0 : tensor<8x32xf32>) outs(%arg1 : tensor<8x16x32xf32>) dimensions = [1] 
    return %broadcasted : tensor<8x16x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<8x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>, sym_name = "broadcast"}> ({
  ^bb0(%arg0: tensor<8x32xf32>, %arg1: tensor<8x16x32xf32>):
    %0 = "linalg.broadcast"(%arg0, %arg1) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<8x32xf32>, tensor<8x16x32xf32>) -> tensor<8x16x32xf32>
    "func.return"(%0) : (tensor<8x16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}


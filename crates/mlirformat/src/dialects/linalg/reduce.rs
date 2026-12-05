#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed};

#[mlir::op(
    "linalg.reduce",
    verifier,
    asm_arg_names = arg_names,
    asm_name = "reduced",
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
        order: Some(Order::Increasing),
        min: None
    }),
    types(
        "inputs" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "inits" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ])
    )
)]
pub struct Reduce<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub dimensions: Attribute<'a>,
    pub combiner: RegionId,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for Reduce<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Reduce::parts(p.ssa(), op);
        let half = parts.operands.len() / 2;
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        let short = Dst::short(p, parts.combiner, true, true);
        if let Some(payload) = &short {
            Dst::print_short(p, *payload)?;
        }
        let (ins, outs) = parts.operands.split_at(half);
        let (ins_ty, outs_ty) = parts.operands_ty.split_at(half);
        operands(p, "ins", ins, ins_ty)?;
        operands(p, "outs", outs, outs_ty)?;
        Dst::print_dense(p, "dimensions", &self.dimensions)?;
        p.attr_dict("", &p.attributes(op), &[])?;
        if short.is_none() {
            Dst::print_long(p, parts.combiner)?;
        }
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Reduce<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let short = Dst::parse_short(p)?;
        let (Some((mut operands, mut operands_ty)), Some((inits, inits_ty))) = (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?, p.eat_kw("outs").then(|| Generic::operands(p)).transpose()?) else {
            return p.err("linalg.reduce: ins(..) outs(..)");
        };
        let dimensions = Dst::parse_dense(p, "dimensions")?;
        let attrs = p.opt_dict()?;
        let result = Dst::results(&inits_ty);
        operands.extend(inits);
        operands_ty.extend(inits_ty);
        let combiner = match short {
            Some((name, given)) => RegionBuilder::new(p, &[], &[], &operands_ty).payload(&name, given, true, true).map_or_else(|| p.err("the body"), Ok)?,
            None => Dst::parse_long(p)?,
        };
        let (__operands, __dimensions, __combiner, __operands_ty, __result, __attrs, __loc,) = (operands, dimensions, combiner, operands_ty, result, attrs, p.opt_loc()?,);
        let op = Reduce { dimensions: __dimensions, ..Default::default() };
        let state = Reduce::state(ReduceParts { operands: __operands, combiner: __combiner, operands_ty: __operands_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

/// MLIR's `ReduceOp::getAsmBlockArgumentNames`: `%in` for the inputs' arguments, `%init` for the
/// inits' (as many of each)
fn arg_names<'a, O: crate::Registry<'a>>(op: &Reduce<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId, region: usize, args: usize) -> AsmNamed {
    let ins = ssa.operands(id).len() / 2;
    (0..args).map(|i| Some(String::from(if i < ins { "in" } else { "init" }))).collect()
}

impl<'a> crate::VerifyOp<'a> for Reduce<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let tys = super::Rules::types_of(ssa, ssa.operands(op));
            if tys.len() % 2 == 1 {
                return Err(alloc::format!("expected equal number of inputs and outputs (required by SameVariadicOperandSize), got {} input(s) and {} output(s)", tys.len() / 2 + 1, tys.len() / 2));
            }
            if tys.is_empty() {
                return Err("expected at least one input".into());
            }
            super::Rules::yields_of(ssa, op, &tys[tys.len() / 2..])?;
            Ok(())
        })
    }
}


impl<'a> crate::DestinationStyleOpInterface<'a> for Reduce<'a> {
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        // its one operand group: the inputs, then the inits (one per result)
        let all = ssa.group_range(op, mlircontext::Part::Operands, 0);
        let inits = ssa.results(op).len();
        (all.end - inits..all.end).map(|i| (op, i)).collect()
    }
}


impl<'a> Reduce<'a> {
    /// Its indexing maps and what upstream derives from them
    fn indexing<'s, O: crate::Registry<'a>>(&self, ssa: &'s mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> super::_indexing::Indexing<'s, 'a, O> {
        super::_indexing::Indexing::new(ssa, op, super::_indexing::reduce_maps(ssa, op))
    }
}

impl<'a> crate::IndexingMapOpInterface<'a> for Reduce<'a> {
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


impl<'a> crate::ConditionallySpeculatable<'a> for Reduce<'a> {
    /// `getGenericSpeculatabilityImpl` (LinalgOps.cpp): of pure tensor semantics, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::generic_speculatability(ssa, op)
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for Reduce<'a> {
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
        accept reduce_accept_0 {
            input: r#"func.func @reduce_memref(%input: memref<16x32x64xf32>,
                         %init: memref<16x64xf32>) {
  linalg.reduce
      ins(%input:memref<16x32x64xf32>)
      outs(%init:memref<16x64xf32>)
      dimensions = [1]
      (%in: f32, %out: f32) {
        %0 = arith.addf %out, %in: f32
        linalg.yield %0: f32
      }
  func.return
}
"#,
            custom: r#"module {
  func.func @reduce_memref(%arg0: memref<16x32x64xf32>, %arg1: memref<16x64xf32>) {
    linalg.reduce { arith.addf } ins(%arg0 : memref<16x32x64xf32>) outs(%arg1 : memref<16x64xf32>) dimensions = [1] 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x32x64xf32>, memref<16x64xf32>) -> (), sym_name = "reduce_memref"}> ({
  ^bb0(%arg0: memref<16x32x64xf32>, %arg1: memref<16x64xf32>):
    "linalg.reduce"(%arg0, %arg1) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "arith.addf"(%arg3, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<16x32x64xf32>, memref<16x64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_1 {
            input: r#"func.func @reduce(%input: tensor<16x32x64xf32>,
                  %init: tensor<16x64xf32>) -> tensor<16x64xf32> {
  %reduce = linalg.reduce
      ins(%input:tensor<16x32x64xf32>)
      outs(%init:tensor<16x64xf32>)
      dimensions = [1]
      (%in: f32, %out: f32) {
        %0 = arith.addf %out, %in: f32
        linalg.yield %0: f32
      }
  func.return %reduce : tensor<16x64xf32>
}
"#,
            custom: r#"module {
  func.func @reduce(%arg0: tensor<16x32x64xf32>, %arg1: tensor<16x64xf32>) -> tensor<16x64xf32> {
    %reduced = linalg.reduce { arith.addf } ins(%arg0 : tensor<16x32x64xf32>) outs(%arg1 : tensor<16x64xf32>) dimensions = [1] 
    return %reduced : tensor<16x64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x32x64xf32>, tensor<16x64xf32>) -> tensor<16x64xf32>, sym_name = "reduce"}> ({
  ^bb0(%arg0: tensor<16x32x64xf32>, %arg1: tensor<16x64xf32>):
    %0 = "linalg.reduce"(%arg0, %arg1) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "arith.addf"(%arg3, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<16x32x64xf32>, tensor<16x64xf32>) -> tensor<16x64xf32>
    "func.return"(%0) : (tensor<16x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_accept_2 {
            input: r#"func.func @reduce_not_short_form_compatible(%input: tensor<16x32x64xf32>,
                             %init: tensor<16x64xf32>) -> tensor<16x64xf32> {
  %reduce = linalg.reduce
    ins(%input:tensor<16x32x64xf32>)
    outs(%init:tensor<16x64xf32>)
    dimensions = [1]
    (%in1: f32, %in2: f32) {
      %0 = arith.addf %in1, %in2: f32
      linalg.yield %in1: f32
    }
  func.return %reduce : tensor<16x64xf32>
}
"#,
            custom: r#"module {
  func.func @reduce_not_short_form_compatible(%arg0: tensor<16x32x64xf32>, %arg1: tensor<16x64xf32>) -> tensor<16x64xf32> {
    %reduced = linalg.reduce ins(%arg0 : tensor<16x32x64xf32>) outs(%arg1 : tensor<16x64xf32>) dimensions = [1] 
      (%in: f32, %init: f32) {
        %0 = arith.addf %in, %init : f32
        linalg.yield %in : f32
      }
    return %reduced : tensor<16x64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x32x64xf32>, tensor<16x64xf32>) -> tensor<16x64xf32>, sym_name = "reduce_not_short_form_compatible"}> ({
  ^bb0(%arg0: tensor<16x32x64xf32>, %arg1: tensor<16x64xf32>):
    %0 = "linalg.reduce"(%arg0, %arg1) <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %1 = "arith.addf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<16x32x64xf32>, tensor<16x64xf32>) -> tensor<16x64xf32>
    "func.return"(%0) : (tensor<16x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reduce_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x32x64xf32>, memref<16x64xf32>) -> (), sym_name = "reduce_memref"}> ({
  ^bb0(%arg0: memref<16x32x64xf32>, %arg1: memref<16x64xf32>):
    "linalg.reduce"() <{dimensions = array<i64: 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "arith.addf"(%arg3, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.reduce' op expected at least one input"#,
        }
    }
}


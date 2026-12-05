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
    "linalg.map",
    verifier,
    asm_arg_names = arg_names,
    asm_name = "mapped",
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
pub struct Map<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(init_ty)]
    pub init: ValueId,
    pub mapper: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Map<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let short = Dst::short(p, self.mapper, false, false);
        if let Some(payload) = &short {
            Dst::print_short(p, payload)?;
        }
        if !self.inputs.is_empty() {
            operands(p, "ins", &self.inputs, &self.inputs_ty)?;
        }
        operands(p, "outs", &[self.init], core::slice::from_ref(&self.init_ty))?;
        p.attr_dict("", &self.attrs, &[])?;
        if short.is_none() {
            Dst::print_long(p, self.mapper)?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Map<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for Map<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let short = Dst::parse_short(p)?;
        let (inputs, inputs_ty) = if p.eat_kw("ins") { Generic::operands(p)? } else { (Vec::new(), Vec::new()) };
        let Some((outs, outs_ty)) = p.eat_kw("outs").then(|| Generic::operands(p)).transpose()? else { return p.err("linalg.map: outs(..)") };
        let ([init], [init_ty]) = (&outs[..], &outs_ty[..]) else { return p.err("linalg.map: one init") };
        let attrs = p.opt_dict()?;
        let mapper = match short {
            Some((name, given)) => {
                let types: Vec<Type<'_>> = inputs_ty.iter().chain([init_ty]).cloned().collect();
                RegionBuilder::new(p, &[], &[], &types).payload(&name, given, false, false)
            }
            None => Dst::parse_long(p)?,
        };
        let (__inputs, __init, __mapper, __inputs_ty, __init_ty, __result, __attrs, __loc,) = (inputs, init.clone(), mapper, inputs_ty, init_ty.clone(), Dst::results(&outs_ty), attrs, p.opt_loc()?,);
        let op = Map { ..Default::default() };
        let state = Map::state(MapParts { inputs: __inputs, init: __init, mapper: __mapper, inputs_ty: __inputs_ty, init_ty: __init_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

/// MLIR's `MapOp::getAsmBlockArgumentNames`: `%in` for the inputs' arguments, `%init` for the init's
fn arg_names<'a, O: crate::Registry<'a>>(op: &Map<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId, region: usize, args: usize) -> AsmNamed {
    let ins = Map::inputs(ssa, id).len();
    (0..args).map(|i| Some(String::from(if i < ins { "in" } else { "init" }))).collect()
}

impl<'a> crate::VerifyOp<'a> for Map<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let tys = super::Rules::types_of(ssa, ssa.operands(op));
            if let Some(init) = tys.last() {
                super::Rules::yields_of(ssa, op, core::slice::from_ref(init))?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept map_accept_0 {
            input: r#"func.func @map_no_inputs(%init: tensor<64xf32>) -> tensor<64xf32> {
   %add = linalg.map
      outs(%init:tensor<64xf32>)
      (%out: f32) {
        %0 = arith.constant 0.0: f32
        linalg.yield %0: f32
      }
  func.return %add : tensor<64xf32>
}
"#,
            custom: r#"module {
  func.func @map_no_inputs(%arg0: tensor<64xf32>) -> tensor<64xf32> {
    %mapped = linalg.map outs(%arg0 : tensor<64xf32>)
      (%init: f32) {
        %cst = arith.constant 0.000000e+00 : f32
        linalg.yield %cst : f32
      }
    return %mapped : tensor<64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>) -> tensor<64xf32>, sym_name = "map_no_inputs"}> ({
  ^bb0(%arg0: tensor<64xf32>):
    %0 = "linalg.map"(%arg0) ({
    ^bb0(%arg1: f32):
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<64xf32>) -> tensor<64xf32>
    "func.return"(%0) : (tensor<64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept map_accept_1 {
            input: r#"func.func @map_unary_memref(%input: memref<64xf32>, %init: memref<64xf32>) {
   linalg.map
      ins(%input:memref<64xf32>)
      outs(%init:memref<64xf32>)
      (%input_elem: f32, %out: f32) {
        %0 = math.absf %input_elem: f32
        linalg.yield %0: f32
      }
  func.return
}
"#,
            custom: r#"module {
  func.func @map_unary_memref(%arg0: memref<64xf32>, %arg1: memref<64xf32>) {
    linalg.map { math.absf } ins(%arg0 : memref<64xf32>) outs(%arg1 : memref<64xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>, memref<64xf32>) -> (), sym_name = "map_unary_memref"}> ({
  ^bb0(%arg0: memref<64xf32>, %arg1: memref<64xf32>):
    "linalg.map"(%arg0, %arg1) ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "math.absf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<64xf32>, memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept map_accept_2 {
            input: r#"func.func @generalize_linalg_map(%arg0: memref<1x8x8x8xf32>, %arg1: memref<1x8x8x8xf32>, %arg2: memref<1x8x8x8xf32>) {
  %cst = arith.constant 0.000000e+00 : f32
  linalg.map {arith.addf} ins(%arg0, %arg1: memref<1x8x8x8xf32>, memref<1x8x8x8xf32>) outs(%arg2 : memref<1x8x8x8xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_linalg_map(%arg0: memref<1x8x8x8xf32>, %arg1: memref<1x8x8x8xf32>, %arg2: memref<1x8x8x8xf32>) {
    %cst = arith.constant 0.000000e+00 : f32
    linalg.map { arith.addf } ins(%arg0, %arg1 : memref<1x8x8x8xf32>, memref<1x8x8x8xf32>) outs(%arg2 : memref<1x8x8x8xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x8x8x8xf32>, memref<1x8x8x8xf32>, memref<1x8x8x8xf32>) -> (), sym_name = "generalize_linalg_map"}> ({
  ^bb0(%arg0: memref<1x8x8x8xf32>, %arg1: memref<1x8x8x8xf32>, %arg2: memref<1x8x8x8xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "linalg.map"(%arg0, %arg1, %arg2) ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %1 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (memref<1x8x8x8xf32>, memref<1x8x8x8xf32>, memref<1x8x8x8xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for Map<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`Map`: its custom form is not read yet (phase 4 2c)")
    }
}

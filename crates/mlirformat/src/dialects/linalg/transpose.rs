#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`linalg.transpose`。"]
#[mlir::op(
    "linalg.transpose",
    asm_name = "transposed",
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
    ods("permutation" = C::DenseArray {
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
pub struct Transpose<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(init_ty)]
    pub init: ValueId,
    #[attr(name = "permutation")]
    pub permutation: Attribute<'a>,
    pub region: RegionId,
    pub input_ty: Type<'a>,
    pub init_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Transpose<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        operands(p, "ins", &[self.input],
                core::slice::from_ref(&self.input_ty))?;
        operands(p, "outs", &[self.init],
                core::slice::from_ref(&self.init_ty))?;
        Dst::print_dense(p, "permutation", &self.permutation)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Transpose<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for Transpose<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (Some((ins, ins_ty)), Some((outs, outs_ty))) =
            (p.eat_kw("ins").then(|| Generic::operands(p)).transpose()?,
                p.eat_kw("outs").then(||
                                Generic::operands(p)).transpose()?) else {
                return p.err("linalg.transpose: ins(..) outs(..)");
            };
        let ([input], [input_ty], [init], [init_ty]) =
            (&ins[..], &ins_ty[..], &outs[..],
                &outs_ty[..]) else {
                return p.err("linalg.transpose: one input, one init");
            };
        let permutation = Dst::parse_dense(p, "permutation")?;
        let attrs = p.opt_dict()?;
        let region =
            RegionBuilder::new(p, &[], &[],
                    &[input_ty.clone(), init_ty.clone()]).identity();
        let (__input, __init, __permutation, __region, __input_ty, __init_ty, __result, __attrs, __loc,) = (input.clone(), init.clone(), permutation, region, input_ty.clone(), init_ty.clone(), Dst::results(&outs_ty), attrs, p.opt_loc()?,);
        let op = Transpose { permutation: __permutation, ..Default::default() };
        let state = Transpose::state(TransposeParts { input: __input, init: __init, region: __region, input_ty: __input_ty, init_ty: __init_ty, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept transpose_accept_0 {
            input: r#"func.func @transpose(%input: memref<?xf32>,
                     %init: memref<?xf32>) {
  linalg.transpose ins(%input:memref<?xf32>)
                   outs(%init:memref<?xf32>)
                   permutation = [0]
  return
}
"#,
            custom: r#"module {
  func.func @transpose(%arg0: memref<?xf32>, %arg1: memref<?xf32>) {
    linalg.transpose ins(%arg0 : memref<?xf32>) outs(%arg1 : memref<?xf32>) permutation = [0] 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>) -> (), sym_name = "transpose"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    "linalg.transpose"(%arg0, %arg1) <{permutation = array<i64: 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_1 {
            input: r#"func.func @transpose_buffer(%input: memref<?xf32>,
                            %init: memref<?xf32>) {
  linalg.transpose ins(%input:memref<?xf32>)
                   outs(%init:memref<?xf32>)
                   permutation = [0]
  func.return
}
"#,
            custom: r#"module {
  func.func @transpose_buffer(%arg0: memref<?xf32>, %arg1: memref<?xf32>) {
    linalg.transpose ins(%arg0 : memref<?xf32>) outs(%arg1 : memref<?xf32>) permutation = [0] 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>) -> (), sym_name = "transpose_buffer"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    "linalg.transpose"(%arg0, %arg1) <{permutation = array<i64: 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<?xf32>, memref<?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_accept_2 {
            input: r#"func.func @transpose_memref(%input: memref<16x32x64xf32>,
                            %init: memref<32x64x16xf32>) {
  linalg.transpose
      ins(%input:memref<16x32x64xf32>)
      outs(%init:memref<32x64x16xf32>)
      permutation = [1, 2, 0]
  func.return
}
"#,
            custom: r#"module {
  func.func @transpose_memref(%arg0: memref<16x32x64xf32>, %arg1: memref<32x64x16xf32>) {
    linalg.transpose ins(%arg0 : memref<16x32x64xf32>) outs(%arg1 : memref<32x64x16xf32>) permutation = [1, 2, 0] 
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x32x64xf32>, memref<32x64x16xf32>) -> (), sym_name = "transpose_memref"}> ({
  ^bb0(%arg0: memref<16x32x64xf32>, %arg1: memref<32x64x16xf32>):
    "linalg.transpose"(%arg0, %arg1) <{permutation = array<i64: 1, 2, 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<16x32x64xf32>, memref<32x64x16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept transpose_cover_0 {
            input: r#"func.func @transpose2D(%A: tensor<16x64xf32>, %Out: tensor<64x16xf32>) -> tensor<64x16xf32> {
  %res = linalg.transpose ins(%A: tensor<16x64xf32>) outs(%Out: tensor<64x16xf32>) permutation = [1,0]
  return %res : tensor<64x16xf32>
}


//
"#,
            custom: r#"module {
  func.func @transpose2D(%arg0: tensor<16x64xf32>, %arg1: tensor<64x16xf32>) -> tensor<64x16xf32> {
    %transposed = linalg.transpose ins(%arg0 : tensor<16x64xf32>) outs(%arg1 : tensor<64x16xf32>) permutation = [1, 0] 
    return %transposed : tensor<64x16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x64xf32>, tensor<64x16xf32>) -> tensor<64x16xf32>, sym_name = "transpose2D"}> ({
  ^bb0(%arg0: tensor<16x64xf32>, %arg1: tensor<64x16xf32>):
    %0 = "linalg.transpose"(%arg0, %arg1) <{permutation = array<i64: 1, 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<16x64xf32>, tensor<64x16xf32>) -> tensor<64x16xf32>
    "func.return"(%0) : (tensor<64x16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for Transpose<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`Transpose`: its custom form is not read yet (phase 4 2c)")
    }
}

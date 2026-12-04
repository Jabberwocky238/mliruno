#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;

/// `memref.generic_atomic_rmw %m[%i] : t { ^bb0(%cur: e): .. } {attrs}` (MemRefOps.cpp): the
/// result the memref's element
#[mlir::op(
    "memref.generic_atomic_rmw",
    custom,
    results(result),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::memref::AtomicYieldOp
    ),
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::AnyFloat
            ]))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat
        ])
    ),
    matches("result type matches element type of memref" = With(
        "memref",
        "result",
        Xf::Elem
    )),
    verifier
)]
pub struct GenericAtomicRMWOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for GenericAtomicRMWOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "] : {} ", self.memref_ty)?;
        p.region(self.atomic_body, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for GenericAtomicRMWOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for GenericAtomicRMWOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (memref, indices) = subscript(p)?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let atomic_body = p.region()?;
        let attrs = p.opt_dict()?;
        let Some(result) = memref_ty.shaped().map(|s| (*s.elem).clone()) else { return p.err("expected a memref") };
        let (__memref, __indices, __atomic_body, __memref_ty, __indices_ty, __result, __attrs, __loc,) = (memref, indices, atomic_body, memref_ty, Type::Index, result, attrs, p.opt_loc()?,);
        let op = GenericAtomicRMWOp { ..Default::default() };
        let state = GenericAtomicRMWOp::state(p, GenericAtomicRMWOpParts { memref: __memref, indices: __indices, atomic_body: __atomic_body, memref_ty: __memref_ty, indices_ty: __indices_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for GenericAtomicRMWOp<'a> {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 0, 1) {
                return Err(format!("invalid number of indices for accessed memref, expected {rank} but got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept generic_atomic_rmw_accept_0 {
            input: r#"func.func @test_atomic_yield(%I: memref<10xf32>, %idx : index) {
  %x = memref.generic_atomic_rmw %I[%idx] : memref<10xf32> {
  ^bb0(%current_value : f32):
    %c1 = arith.constant 1.0 : f32
    memref.atomic_yield %c1 : f32
  }
  func.return
}
"#,
            custom: r#"module {
  func.func @test_atomic_yield(%arg0: memref<10xf32>, %arg1: index) {
    %0 = memref.generic_atomic_rmw %arg0[%arg1] : memref<10xf32> {
    ^bb0(%arg2: f32):
      %cst = arith.constant 1.000000e+00 : f32
      memref.atomic_yield %cst : f32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test_atomic_yield"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "memref.generic_atomic_rmw"(%arg0, %arg1) ({
    ^bb0(%arg2: f32):
      %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.atomic_yield"(%1) : (f32) -> ()
    }) : (memref<10xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept generic_atomic_rmw_accept_1 {
            input: r#"llvm.func @generic_atomic_rmw_in_alloca_scope() {
  %c1 = arith.constant 1 : index
  %alloc = memref.alloc() : memref<2x3xi32>
  memref.alloca_scope  {
    %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
    ^bb0(%arg0: i32):
      memref.atomic_yield %arg0 : i32
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @generic_atomic_rmw_in_alloca_scope() {
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() : memref<2x3xi32>
    memref.alloca_scope  {
      %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
      ^bb0(%arg0: i32):
        memref.atomic_yield %arg0 : i32
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
        "memref.atomic_yield"(%arg0) : (i32) -> ()
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify generic_atomic_rmw_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, index) -> (), sym_name = "test_atomic_yield"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: index):
    %0 = "memref.generic_atomic_rmw"(%arg0) ({
    ^bb0(%arg2: f32):
      %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "memref.atomic_yield"(%1) : (f32) -> ()
    }) : (memref<10xf32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.generic_atomic_rmw' op invalid number of indices for accessed memref, expected 1 but got 0"#,
        }
    }
}

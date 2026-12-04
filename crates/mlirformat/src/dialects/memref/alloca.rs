#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;

/// `memref.alloca`: stack memory allocation operation
///
/// The `alloca` operation allocates memory on the stack, to be automatically
/// released when control transfers back from the region of its closest
/// surrounding operation with an
/// [`AutomaticAllocationScope`](../Traits/#automaticallocationscope) trait.
/// The amount of memory allocated is specified by its memref and additional
/// operands. For example:
///
/// ```mlir
/// %0 = memref.alloca() : memref<8x64xf32>
/// ```
///
/// The optional list of dimension operands are bound to the dynamic dimensions
/// specified in its memref type. In the example below, the SSA value '%d' is
/// bound to the second dimension of the memref (which is dynamic).
///
/// ```mlir
/// %0 = memref.alloca(%d) : memref<8x?xf32>
/// ```
///
/// The optional list of symbol operands are bound to the symbols of the
/// memref's affine map. In the example below, the SSA value '%s' is bound to
/// the symbol 's0' in the affine map specified in the allocs memref type.
///
/// ```mlir
/// %0 = memref.alloca()[%s] : memref<8x64xf32,
///                            affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>>
/// ```
///
/// This operation returns a single SSA value of memref type, which can be used
/// by subsequent load and store operations. An optional alignment attribute, if
/// specified, guarantees alignment at least to that boundary. If not specified,
/// an alignment on any convenient boundary compatible with the type will be
/// chosen.
#[mlir::op(
    "memref.alloca",
    asm_name = "alloca",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    results(memref),
    traits(AttrSizedOperandSegments),
    effects(alloc(
        result = 0,
        resource = "AutomaticAllocationScopeResource"
    )),
    types(
        "dynamicSizes" = Tp::Index,
        "symbolOperands" = Tp::Index
    ),
    verifier
)]
pub struct AllocaOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(symbol_operands_ty, name = "symbolOperands")]
    pub symbol_operands: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub symbol_operands_ty: Type<'a>,
    pub memref: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AllocaOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            // a memref of no layout has no symbol
            if let (Some(sizes), Some(crate::Type::Shaped(s))) = (Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>()), __outputs.first())
                && s.extras.is_empty()
                && let Some(n) = sizes.get(1).filter(|n| **n != 0)
            {
                return Err(format!("symbol operand count does not equal memref symbol count: expected 0, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloca_accept_0 {
            input: r#"func.func @alloca() {
  %0 = memref.alloca() : memref<2xf32>
  return
}
"#,
            custom: r#"module {
  func.func @alloca() {
    %alloca = memref.alloca() : memref<2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_accept_1 {
            input: r#"func.func @alloca_rank0() {
  %0 = memref.alloca() : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @alloca_rank0() {
    %alloca = memref.alloca() : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloca_rank0"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_accept_2 {
            input: r#"func.func @test_memref_load_int() {
  %ptr = memref.alloca() {test.ptr} : memref<i64>
  return
}
"#,
            custom: r#"module {
  func.func @test_memref_load_int() {
    %alloca = memref.alloca() {test.ptr} : memref<i64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_memref_load_int"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {test.ptr} : () -> memref<i64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_cover_0 {
            input: r#"func.func @alloca_dynamic(%n: index) -> memref<?x4xf32> {
  %0 = memref.alloca(%n) : memref<?x4xf32>
  return %0 : memref<?x4xf32>
}
"#,
            custom: r#"module {
  func.func @alloca_dynamic(%arg0: index) -> memref<?x4xf32> {
    %alloca = memref.alloca(%arg0) : memref<?x4xf32>
    return %alloca : memref<?x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> memref<?x4xf32>, sym_name = "alloca_dynamic"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloca"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?x4xf32>
    "func.return"(%0) : (memref<?x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %0 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>, alignment = 1 : i64}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @alloca() {
    %alloca = memref.alloca() {alignment = 1 : i64} : memref<2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "alloca"}> ({
    %0 = "memref.alloca"() <{alignment = 1 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify alloca_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> memref<?x4xf32>, sym_name = "alloca_dynamic"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloca"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<?x4xf32>
    "func.return"(%0) : (memref<?x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.alloca' op symbol operand count does not equal memref symbol count: expected 0, got 1"#,
        }
    }
}

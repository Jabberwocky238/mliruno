#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.dma_wait`: affine dma wait operation
///
/// The `affine.dma_wait` op blocks until the completion of a DMA operation
/// associated with the tag element `%tag[%index]`. `%tag` is a memref, and
/// `%index` has to be an index with the same restrictions as any load/store
/// index. In particular, index for each memref dimension must be an affine
/// expression of loop induction variables and symbols. `%num_elements` is the
/// number of elements associated with the DMA operation.
///
/// Example:
///
/// ```mlir
/// affine.dma_start %src[%i, %j], %dst[%k, %l], %tag[%index], %num_elements :
///   memref<2048xf32, 0>, memref<256xf32, 1>, memref<1xi32, 2>
/// ...
/// affine.dma_wait %tag[%index], %num_elements : memref<1xi32, 2>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "affine.dma_wait",
    custom,
    traits(MemRefsNormalizable),
    effects(custom)
)]
pub struct AffineDmaWaitOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub tag_map: Attribute<'a>,
    pub operand_ty: Vec<Type<'a>>,
}

/// `affine.dma_wait %tag[%i], %n : memref<..>`
impl<'a> crate::Parse<'a> for AffineDmaWaitOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (tag, map, idx) = read_sub(p)?;
        p.expect(",")?;
        let n = p.value()?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let tag_ty = p.ty()?;
        let mut operand_ty = alloc::vec![tag_ty];
        operand_ty.extend(idx.iter().map(|_| crate::Type::Index));
        operand_ty.push(crate::Type::Index);
        let mut operand = alloc::vec![tag];
        operand.extend(idx);
        operand.push(n);
        dict.push(crate::op::named("tag_map", map));
        let mut op = AffineDmaWaitOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, AffineDmaWaitOp::state(AffineDmaWaitOpParts { operand, operand_ty }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffineDmaWaitOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffineDmaWaitOp::parts(p.ssa(), op);
        let Some(n) = arity(p, &self.tag_map) else { return p.generic(op) };
        let ([tag, rest @ ..], [tag_ty, ..]) = (parts.operand.as_slice(), parts.operand_ty.as_slice()) else { return p.generic(op) };
        let ([idx @ .., count], true) = (rest, rest.len() == n + 1) else { return p.generic(op) };
        let Some(sub) = write_sub(p, &self.tag_map, idx) else { return p.generic(op) };
        let attrs = crate::op::visible(p, op, &["tag_map"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(*tag)?;
        write!(p, "{sub}, ")?;
        p.value(*count)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {tag_ty}")
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for AffineDmaWaitOp<'a> {
    /// `AffineDmaWaitOp::getEffects` (AffineOps.cpp): a read of the tag memref
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        ssa.operands(op).first().map(|t| alloc::vec![E::on(EffectKind::Read, Some(*t))]).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dma_wait_accept_0 {
            input: r#"func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
  %c0 = arith.constant 0 : index
  %alloc = memref.alloc() : memref<1xf32>
  %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
  affine.for %arg2 = 0 to 1 {
    affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
    affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<1xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    affine.for %arg2 = 0 to 1 {
      affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
      affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"(%1, %arg0, %2, %arg0, %1, %0, %0) <{dst_map = #map, src_map = #map1, tag_map = #map1}> : (memref<1xf32>, index, memref<100x100xf32, 2>, index, memref<1xf32>, index, index) -> ()
      "affine.dma_wait"(%1, %0, %0) <{tag_map = #map1}> : (memref<1xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_wait_accept_1 {
            input: r#"func.func @test0(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = memref.alloc() : memref<100x100xf32, affine_map<(d0, d1) -> (d0, d1)>, 2>
  %2 = memref.alloc() : memref<1xi32>
  %c0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      affine.dma_start %0[%i0, %i1], %1[%i0, %i1], %2[%c0], %c64
        : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
      affine.dma_wait %2[%c0], %c64 : memref<1xi32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test0(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    %alloc_1 = memref.alloc() : memref<1xi32>
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        affine.dma_start %alloc[%arg2, %arg3], %alloc_0[%arg2, %arg3], %alloc_1[%c0], %c64 : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
        affine.dma_wait %alloc_1[%c0], %c64 : memref<1xi32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test0"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg3: index):
        "affine.dma_start"(%0, %arg2, %arg3, %1, %arg2, %arg3, %2, %3, %4) <{dst_map = #map, src_map = #map, tag_map = #map1}> : (memref<100x100xf32>, index, index, memref<100x100xf32, 2>, index, index, memref<1xi32>, index, index) -> ()
        "affine.dma_wait"(%2, %3, %4) <{tag_map = #map1}> : (memref<1xi32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_wait_accept_2 {
            input: r#"func.func @test2(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = memref.alloc() : memref<100x100xf32, affine_map<(d0, d1) -> (d0, d1)>, 2>
  %2 = memref.alloc() : memref<1xi32>
  %c0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      affine.dma_start %0[%i0 + %arg0, %i1], %1[%i0, %i1 + %arg1 + 5],
                       %2[%c0], %c64
        : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
      affine.dma_wait %2[%c0], %c64 : memref<1xi32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test2(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    %alloc_1 = memref.alloc() : memref<1xi32>
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        affine.dma_start %alloc[%arg2 + %arg0, %arg3], %alloc_0[%arg2, %arg3 + %arg1 + 5], %alloc_1[%c0], %c64 : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
        affine.dma_wait %alloc_1[%c0], %c64 : memref<1xi32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1 + d2 + 5)>
#map1 = affine_map<(d0, d1, d2) -> (d0 + d1, d2)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<() -> (0)>
#map4 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test2"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
      ^bb0(%arg3: index):
        "affine.dma_start"(%0, %arg2, %arg0, %arg3, %1, %arg2, %arg3, %arg1, %2, %3, %4) <{dst_map = #map, src_map = #map1, tag_map = #map2}> : (memref<100x100xf32>, index, index, index, memref<100x100xf32, 2>, index, index, index, memref<1xi32>, index, index) -> ()
        "affine.dma_wait"(%2, %3, %4) <{tag_map = #map2}> : (memref<1xi32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

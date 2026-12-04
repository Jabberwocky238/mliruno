#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Affine as Rules;
use crate::ShapedKind;

/// `affine.vector_store`: affine vector store operation
///
/// The `affine.vector_store` is the vector counterpart of
/// [affine.store](#affinestore-mliraffinestoreop). It writes a
/// [vector](Builtin.md/#vectortype), supplied as its first operand,
/// into a slice within a [MemRef](Builtin.md/#memreftype) of the same base
/// elemental type, supplied as its second operand.
/// The index for each memref dimension is an affine expression of loop
/// induction variables and symbols. These indices determine the start position
/// of the write within the memref. The shape of the input vector determines the
/// shape of the slice written to the memref. This slice is contiguous along the
/// respective dimensions of the shape. Strided vector stores will be supported
/// in the future.
/// An affine expression of loop IVs and symbols must be specified for each
/// dimension of the memref. The keyword `symbol` can be used to indicate SSA
/// identifiers which are symbolic.
///
/// Example 1: 8-wide f32 vector store.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0 + 3, %i1 + 7] : memref<100x100xf32>, vector<8xf32>
/// ```
///
/// Example 2: 4-wide f32 vector store. Uses `symbol` keyword for symbols `%n` and `%m`.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0 + symbol(%n), %i1 + symbol(%m)] : memref<100x100xf32>, vector<4xf32>
/// ```
///
/// Example 3: 2-dim f32 vector store.
///
/// ```mlir
/// affine.vector_store %v0, %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
/// ```
///
/// TODOs:
/// * Add support for strided vector stores.
/// * Consider adding a permutation map to permute the slice that is written to memory
/// (see [vector.transfer_write](../Vector/#vectortransfer_write-mlirvectortransferwriteop)).
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "affine.vector_store",
    custom,
    traits(MemRefsNormalizable),
    effects(write(operand = 1)),
    types(
        "value" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    ),
    verifier
)]
pub struct AffineVectorStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AffineVectorStoreOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len();
            let (memref, vector) = match (&*v.ssa().name(op), __inputs.as_slice(), __outputs.first()) {
                ("affine.vector_load", [m, ..], Some(r)) if typed => (m, r),
                ("affine.vector_store", [val, m, ..], _) if typed => (m, val),
                _ => return Ok(()),
            };
            if let (Some(a), Some(b)) = (Rules::elem(memref, ShapedKind::MemRef), Rules::elem(vector, ShapedKind::Vector))
                && a != b
            {
                return Err("requires memref and vector types of the same elemental type".into());
            }
            Ok(())
        })
    }
}

/// `affine.vector_store %v, %m[%i + 1] {..} : memref<..>, vector<..>`
impl<'a> crate::Parse<'a> for AffineVectorStoreOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let value = p.value()?;
        p.expect(",")?;
        let (memref, map, indices) = read_sub(p)?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.expect(",")?;
        let value_ty = p.ty()?;
        dict.push(crate::op::named("map", map));
        let mut op = AffineVectorStoreOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = AffineVectorStoreOpParts { value, memref, indices, value_ty, memref_ty, indices_ty: crate::Type::Index };
        Ok((op, AffineVectorStoreOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffineVectorStoreOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffineVectorStoreOp::parts(p.ssa(), op);
        let Some(sub) = write_sub(p, &self.map, &parts.indices) else { return p.generic(op) };
        let attrs = crate::op::visible(p, op, &["map"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.value)?;
        p.write_str(", ")?;
        p.value(parts.memref)?;
        p.write_str(&sub)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}, {}", parts.memref_ty, parts.value_ty)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept vector_store_accept_0 {
            input: r#"func.func @affine_vector_store(%arg0 : index) {
  %0 = memref.alloc() : memref<100xf32>
  %1 = arith.constant dense<11.0> : vector<4xf32>
  affine.for %i0 = 0 to 16 {
    affine.vector_store %1, %0[%i0 - symbol(%arg0) + 7] : memref<100xf32>, vector<4xf32>
}
  return
}
"#,
            custom: r#"module {
  func.func @affine_vector_store(%arg0: index) {
    %alloc = memref.alloc() : memref<100xf32>
    %cst = arith.constant dense<1.100000e+01> : vector<4xf32>
    affine.for %arg1 = 0 to 16 {
      affine.vector_store %cst, %alloc[%arg1 - symbol(%arg0) + 7] : memref<100xf32>, vector<4xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0)[s0] -> (d0 - s0 + 7)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (16)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "affine_vector_store"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100xf32>
    %1 = "arith.constant"() <{value = dense<1.100000e+01> : vector<4xf32>}> : () -> vector<4xf32>
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg1: index):
      "affine.vector_store"(%1, %0, %arg1, %arg0) <{map = #map}> : (vector<4xf32>, memref<100xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_store_accept_1 {
            input: r#"func.func @vector_store_2d() {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = arith.constant dense<11.0> : vector<2x8xf32>
  affine.for %i0 = 0 to 16 step 2{
    affine.for %i1 = 0 to 16 step 8 {
      affine.vector_store %1, %0[%i0, %i1] : memref<100x100xf32>, vector<2x8xf32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @vector_store_2d() {
    %alloc = memref.alloc() : memref<100x100xf32>
    %cst = arith.constant dense<1.100000e+01> : vector<2x8xf32>
    affine.for %arg0 = 0 to 16 step 2 {
      affine.for %arg1 = 0 to 16 step 8 {
        affine.vector_store %cst, %alloc[%arg0, %arg1] : memref<100x100xf32>, vector<2x8xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (16)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "vector_store_2d"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "arith.constant"() <{value = dense<1.100000e+01> : vector<2x8xf32>}> : () -> vector<2x8xf32>
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 2 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 8 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg1: index):
        "affine.vector_store"(%1, %0, %arg0, %arg1) <{map = #map}> : (vector<2x8xf32>, memref<100x100xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_store_accept_2 {
            input: r#"func.func @vector_load_vector_store_iv() {
  %0 = memref.alloc() : memref<100x100xf32>
  affine.for %i0 = 0 to 16 {
    affine.for %i1 = 0 to 16 step 8 {
      %1 = affine.vector_load %0[%i0, %i1] : memref<100x100xf32>, vector<8xf32>
      affine.vector_store %1, %0[%i0, %i1] : memref<100x100xf32>, vector<8xf32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @vector_load_vector_store_iv() {
    %alloc = memref.alloc() : memref<100x100xf32>
    affine.for %arg0 = 0 to 16 {
      affine.for %arg1 = 0 to 16 step 8 {
        %0 = affine.vector_load %alloc[%arg0, %arg1] : memref<100x100xf32>, vector<8xf32>
        affine.vector_store %0, %alloc[%arg0, %arg1] : memref<100x100xf32>, vector<8xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (16)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "vector_load_vector_store_iv"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 8 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg1: index):
        %1 = "affine.vector_load"(%0, %arg0, %arg1) <{map = #map}> : (memref<100x100xf32>, index, index) -> vector<8xf32>
        "affine.vector_store"(%1, %0, %arg0, %arg1) <{map = #map}> : (vector<8xf32>, memref<100x100xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify vector_store_reject_verify_3 {
            input: r#"func.func @vector_store_invalid_vector_type() {
  %0 = memref.alloc() : memref<100xf32>
  %1 = arith.constant dense<7.0> : vector<8xf64>
  affine.for %i0 = 0 to 16 step 8 {
    affine.vector_store %1, %0[%i0] : memref<100xf32>, vector<8xf64>
  }
  return
}
"#,
            error: r#"'affine.vector_store' op requires memref and vector types of the same elemental type"#,
        }
        reject_verify vector_store_reject_verify_4 {
            input: r#"func.func @vector_store_vector_memref() {
  %0 = memref.alloc() : memref<100xvector<8xf32>>
  %1 = arith.constant dense<7.0> : vector<8xf32>
  affine.for %i0 = 0 to 4 {
    affine.vector_store %1, %0[%i0] : memref<100xvector<8xf32>>, vector<8xf32>
  }
  return
}
"#,
            error: r#"'affine.vector_store' op requires memref and vector types of the same elemental type"#,
        }
        accept vector_store_cover_0 {
            input: r#"func.func @vector_loop_all_invariant() {
  %m1 = memref.alloc() : memref<4xf32>
  %m2 = memref.alloc() : memref<4xf32>
  %m3 = memref.alloc() : memref<4xf32>
  affine.for %arg0 = 0 to 10 {
    %v0 = affine.vector_load %m1[0] : memref<4xf32>, vector<4xf32>
    %v1 = affine.vector_load %m2[0] : memref<4xf32>, vector<4xf32>
    %v2 = arith.addf %v0, %v1 : vector<4xf32>
    affine.vector_store %v2, %m3[0] : memref<4xf32>, vector<4xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @vector_loop_all_invariant() {
    %alloc = memref.alloc() : memref<4xf32>
    %alloc_0 = memref.alloc() : memref<4xf32>
    %alloc_1 = memref.alloc() : memref<4xf32>
    affine.for %arg0 = 0 to 10 {
      %0 = affine.vector_load %alloc[0] : memref<4xf32>, vector<4xf32>
      %1 = affine.vector_load %alloc_0[0] : memref<4xf32>, vector<4xf32>
      %2 = arith.addf %0, %1 : vector<4xf32>
      affine.vector_store %2, %alloc_1[0] : memref<4xf32>, vector<4xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "vector_loop_all_invariant"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xf32>
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      %3 = "affine.vector_load"(%0) <{map = #map}> : (memref<4xf32>) -> vector<4xf32>
      %4 = "affine.vector_load"(%1) <{map = #map}> : (memref<4xf32>) -> vector<4xf32>
      %5 = "arith.addf"(%3, %4) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
      "affine.vector_store"(%5, %2) <{map = #map}> : (vector<4xf32>, memref<4xf32>) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

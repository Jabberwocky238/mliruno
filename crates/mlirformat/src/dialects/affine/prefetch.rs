#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.prefetch`: affine prefetch operation
///
/// The `affine.prefetch` op prefetches data from a memref location described
/// with an affine subscript similar to affine.load, and has three attributes:
/// a read/write specifier, a locality hint, and a cache type specifier as shown
/// below:
///
/// ```mlir
/// affine.prefetch %0[%i, %j + 5], read, locality<3>, data : memref<400x400xi32>
/// ```
///
/// The read/write specifier is either 'read' or 'write', the locality hint
/// specifier ranges from locality<0> (no locality) to locality<3> (extremely
/// local keep in cache). The cache type specifier is either 'data' or 'instr'
/// and specifies whether the prefetch is performed on data cache or on
/// instruction cache.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "affine.prefetch",
    custom,
    traits(MemRefsNormalizable),
    ods(
        "isWrite" = C::Bool,
        "isDataCache" = C::Bool
    ),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    )
)]
pub struct AffinePrefetchOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "isWrite")]
    pub is_write: Attribute<'a>,
    #[attr(name = "localityHint", int = "i32")]
    pub locality_hint: Attribute<'a>,
    #[attr(name = "isDataCache")]
    pub is_data_cache: Attribute<'a>,
    pub map: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

/// `affine.prefetch %m[%i], read, locality<3>, data : memref<..>`
impl<'a> crate::Parse<'a> for AffinePrefetchOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (memref, map, indices) = read_sub(p)?;
        p.expect(",")?;
        let write = match p.ident()? {
            "read" => false,
            "write" => true,
            _ => return p.err("rw specifier has to be 'read' or 'write'"),
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        let locality: i64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let data = match p.ident()? {
            "data" => true,
            "instr" => false,
            _ => return p.err("cache type has to be 'data' or 'instr'"),
        };
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        dict.extend([crate::op::named("isDataCache", Attribute::Bool(data)), crate::op::named("isWrite", Attribute::Bool(write)), crate::op::named("localityHint", Attribute::i32(locality)), crate::op::named("map", map)]);
        let mut op = AffinePrefetchOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = AffinePrefetchOpParts { memref, indices, memref_ty, indices_ty: crate::Type::Index };
        Ok((op, AffinePrefetchOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffinePrefetchOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffinePrefetchOp::parts(p.ssa(), op);
        let Some(sub) = write_sub(p, &self.map, &parts.indices) else { return p.generic(op) };
        let write = matches!(self.is_write, Attribute::Bool(true));
        let data = matches!(self.is_data_cache, Attribute::Bool(true));
        let Ok(locality) = self.locality_hint.int() else { return p.generic(op) };
        let attrs = crate::op::visible(p, op, &["map", "isWrite", "isDataCache", "localityHint"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.memref)?;
        write!(p, "{sub}, {}, locality<{locality}>, {}", if write { "write" } else { "read" }, if data { "data" } else { "instr" })?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", parts.memref_ty)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept prefetch_accept_0 {
            input: r#"func.func @prefetch_canonicalize(%arg0: memref<512xf32>) -> () {
  affine.for %arg3 = 0 to 8  {
    %1 = affine.apply affine_map<(d0) -> (d0 * 64)>(%arg3)
    affine.prefetch %arg0[%1], read, locality<3>, data : memref<512xf32>
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * 64)>
module {
  func.func @prefetch_canonicalize(%arg0: memref<512xf32>) {
    affine.for %arg1 = 0 to 8 {
      %0 = affine.apply #map(%arg1)
      affine.prefetch %arg0[%0], read, locality<3>, data : memref<512xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 * 64)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (8)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<512xf32>) -> (), sym_name = "prefetch_canonicalize"}> ({
  ^bb0(%arg0: memref<512xf32>):
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg1: index):
      %0 = "affine.apply"(%arg1) <{map = #map}> : (index) -> index
      "affine.prefetch"(%arg0, %0) <{isDataCache = true, isWrite = false, localityHint = 3 : i32, map = #map1}> : (memref<512xf32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_1 {
            input: r#"func.func @test_prefetch(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      %1 = affine.load %0[%i0 + 3, %i1 + 7] : memref<100x100xf32>
      affine.prefetch %0[%i0 + 3, %i1 + 11], write, locality<0>, data : memref<100x100xf32>
      affine.prefetch %0[%i0, %i1 + 1], read, locality<3>, instr : memref<100x100xf32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test_prefetch(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        %0 = affine.load %alloc[%arg2 + 3, %arg3 + 7] : memref<100x100xf32>
        affine.prefetch %alloc[%arg2 + 3, %arg3 + 11], write, locality<0>, data : memref<100x100xf32>
        affine.prefetch %alloc[%arg2, %arg3 + 1], read, locality<3>, instr : memref<100x100xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0 + 3, d1 + 7)>
#map1 = affine_map<(d0, d1) -> (d0 + 3, d1 + 11)>
#map2 = affine_map<(d0, d1) -> (d0, d1 + 1)>
#map3 = affine_map<() -> (0)>
#map4 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test_prefetch"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
      ^bb0(%arg3: index):
        %1 = "affine.load"(%0, %arg2, %arg3) <{map = #map}> : (memref<100x100xf32>, index, index) -> f32
        "affine.prefetch"(%0, %arg2, %arg3) <{isDataCache = true, isWrite = true, localityHint = 0 : i32, map = #map1}> : (memref<100x100xf32>, index, index) -> ()
        "affine.prefetch"(%0, %arg2, %arg3) <{isDataCache = false, isWrite = false, localityHint = 3 : i32, map = #map2}> : (memref<100x100xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify prefetch_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0 * 64)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (8)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<512xf32>) -> (), sym_name = "prefetch_canonicalize"}> ({
  ^bb0(%arg0: memref<512xf32>):
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg1: index):
      %0 = "affine.apply"(%arg1) <{map = #map}> : (index) -> index
      "affine.prefetch"(%arg0) <{isDataCache = true, isWrite = false, localityHint = 3 : i32, map = #map1}> : (memref<512xf32>) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'affine.prefetch' op too few operands"#,
        }
    }
}

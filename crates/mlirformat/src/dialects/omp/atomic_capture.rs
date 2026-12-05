#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.capture`: performs an atomic capture
///
/// This operation performs an atomic capture.
///
/// The region has the following allowed forms:
/// ```text
///   omp.atomic.capture {
///     omp.atomic.update ...
///     omp.atomic.read ...
///     omp.terminator
///   }
///
///   omp.atomic.capture {
///     omp.atomic.read ...
///     omp.atomic.update ...
///     omp.terminator
///   }
///
///   omp.atomic.capture {
///     omp.atomic.read ...
///     omp.atomic.write ...
///     omp.terminator
///   }
/// ```
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
#[mlir::op(
    "omp.atomic.capture",
    custom,
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = TerminatorOp
    ),
    ods(
        "hint" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "memory_order" = C::DialectCases(
            "omp.memoryorderkind",
            Pick::OneOf(&[
                "seq_cst",
                "acq_rel",
                "acquire",
                "release",
                "relaxed"
            ])
        )
    )
)]
pub struct AtomicCaptureOp<'a> {
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub region: RegionId,
}

impl<'a> crate::Parse<'a> for AtomicCaptureOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;

        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.atomic.capture` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = AtomicCaptureOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = AtomicCaptureOpParts { region, __lifetime: core::marker::PhantomData };
        Ok((op, AtomicCaptureOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AtomicCaptureOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AtomicCaptureOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_capture_accept_0 {
            input: r#"llvm.func @omp_opaque_pointers(%arg0 : !llvm.ptr, %arg1: !llvm.ptr, %expr: i32) -> () {
  omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32

  omp.atomic.capture memory_order(acq_rel) {
    omp.atomic.read %arg0 = %arg1 : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.update %arg1 : !llvm.ptr {
    ^bb0(%xval: i32):
      %newval = llvm.add %xval, %expr : i32
      omp.yield(%newval : i32)
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_opaque_pointers(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32) {
    omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.capture memory_order(acq_rel) {
      omp.atomic.read %arg0 = %arg1 : !llvm.ptr, !llvm.ptr, i32
      omp.atomic.update %arg1 : !llvm.ptr {
      ^bb0(%arg3: i32):
        %0 = llvm.add %arg3, %arg2 : i32
        omp.yield(%0 : i32)
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_opaque_pointers", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32):
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.atomic.capture"() <{memory_order = #omp<memoryorderkind acq_rel>}> ({
      "omp.atomic.read"(%arg1, %arg0) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.atomic.update"(%arg1) ({
      ^bb0(%arg3: i32):
        %0 = "llvm.add"(%arg3, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.yield"(%0) : (i32) -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_capture_accept_1 {
            input: r#"llvm.func @omp_atomic_capture_complex_swap(%x_arg: !llvm.ptr, %v_arg: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.undef : !llvm.struct<(f32, f32)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f32, f32)>
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f32, f32)>
    omp.atomic.capture {
      omp.atomic.read %v_arg = %x_arg : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
      omp.atomic.write %x_arg = %3 : !llvm.ptr, !llvm.struct<(f32, f32)>
    }
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_capture_complex_swap(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
    %1 = llvm.mlir.undef : !llvm.struct<(f32, f32)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f32, f32)> 
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f32, f32)> 
    omp.atomic.capture {
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
      omp.atomic.write %arg0 = %3 : !llvm.ptr, !llvm.struct<(f32, f32)>
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_capture_complex_swap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "llvm.mlir.undef"() : () -> !llvm.struct<(f32, f32)>
    %2 = "llvm.insertvalue"(%1, %0) <{position = array<i64: 0>}> : (!llvm.struct<(f32, f32)>, f32) -> !llvm.struct<(f32, f32)>
    %3 = "llvm.insertvalue"(%2, %0) <{position = array<i64: 1>}> : (!llvm.struct<(f32, f32)>, f32) -> !llvm.struct<(f32, f32)>
    "omp.atomic.capture"() ({
      "omp.atomic.read"(%arg0, %arg1) <{element_type = !llvm.struct<(f32, f32)>}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.atomic.write"(%arg0, %3) : (!llvm.ptr, !llvm.struct<(f32, f32)>) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_capture_accept_2 {
            input: r#"llvm.func @omp_atomic_capture_complex8_swap(%x_arg: !llvm.ptr, %v_arg: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f64) : f64
    %1 = llvm.mlir.undef : !llvm.struct<(f64, f64)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f64, f64)>
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f64, f64)>
    omp.atomic.capture {
      omp.atomic.read %v_arg = %x_arg : !llvm.ptr, !llvm.ptr, !llvm.struct<(f64, f64)>
      omp.atomic.write %x_arg = %3 : !llvm.ptr, !llvm.struct<(f64, f64)>
    }
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_capture_complex8_swap(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.mlir.constant(1.000000e+00 : f64) : f64
    %1 = llvm.mlir.undef : !llvm.struct<(f64, f64)>
    %2 = llvm.insertvalue %0, %1[0] : !llvm.struct<(f64, f64)> 
    %3 = llvm.insertvalue %0, %2[1] : !llvm.struct<(f64, f64)> 
    omp.atomic.capture {
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, !llvm.struct<(f64, f64)>
      omp.atomic.write %arg0 = %3 : !llvm.ptr, !llvm.struct<(f64, f64)>
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_capture_complex8_swap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
    %1 = "llvm.mlir.undef"() : () -> !llvm.struct<(f64, f64)>
    %2 = "llvm.insertvalue"(%1, %0) <{position = array<i64: 0>}> : (!llvm.struct<(f64, f64)>, f64) -> !llvm.struct<(f64, f64)>
    %3 = "llvm.insertvalue"(%2, %0) <{position = array<i64: 1>}> : (!llvm.struct<(f64, f64)>, f64) -> !llvm.struct<(f64, f64)>
    "omp.atomic.capture"() ({
      "omp.atomic.read"(%arg0, %arg1) <{element_type = !llvm.struct<(f64, f64)>}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.atomic.write"(%arg0, %3) : (!llvm.ptr, !llvm.struct<(f64, f64)>) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

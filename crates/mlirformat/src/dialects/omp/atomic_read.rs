#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.read`: performs an atomic read
///
/// This operation performs an atomic read.
///
/// The operand `x` is the address from where the value is atomically read.
/// The operand `v` is the address where the value is stored after reading.
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
#[mlir::op(
    "omp.atomic.read",
    custom,
    ods(
        "element_type" = C::Type(None),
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
    ),
    types(
        "x" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "v" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct AtomicReadOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(v_ty)]
    pub v: ValueId,
    pub element_type: Attribute<'a>,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub x_ty: Type<'a>,
    pub v_ty: Type<'a>,
}

impl<'a> crate::Parse<'a> for AtomicReadOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let Some((x, x_ty)) = r.one("x") else { return p.err("expected `x`") };
        let Some((v, v_ty)) = r.one("v") else { return p.err("expected `v`") };
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.atomic.read` has no operands `{g}`"));
        }
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = AtomicReadOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = AtomicReadOpParts { x, v, x_ty, v_ty };
        Ok((op, AtomicReadOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AtomicReadOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AtomicReadOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("x", core::slice::from_ref(&parts.x)), ("v", core::slice::from_ref(&parts.v))]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomic_read_accept_0 {
            input: r#"func.func @atomic_read(%a: !llvm.ptr, %b: !llvm.ptr) -> () {
  omp.atomic.read %b = %a memory_order(acquire) hint(contended) : !llvm.ptr, !llvm.ptr, i32
  return
}
"#,
            custom: r#"module {
  func.func @atomic_read(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    omp.atomic.read %arg1 = %arg0 hint(contended) memory_order(acquire) : !llvm.ptr, !llvm.ptr, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr) -> (), sym_name = "atomic_read"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32, hint = 2 : i64, memory_order = #omp<memoryorderkind acquire>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_read_accept_1 {
            input: r#"llvm.func @omp_atomic_read(%arg0 : !llvm.ptr, %arg1 : !llvm.ptr) -> () {

  omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32

  omp.atomic.read %arg1 = %arg0 memory_order(seq_cst) : !llvm.ptr, !llvm.ptr, i32

  omp.atomic.read %arg1 = %arg0 memory_order(acquire) : !llvm.ptr, !llvm.ptr, i32

  omp.atomic.read %arg1 = %arg0 memory_order(relaxed) : !llvm.ptr, !llvm.ptr, i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_read(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.read %arg1 = %arg0 memory_order(seq_cst) : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.read %arg1 = %arg0 memory_order(acquire) : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.read %arg1 = %arg0 memory_order(relaxed) : !llvm.ptr, !llvm.ptr, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_read", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32, memory_order = #omp<memoryorderkind seq_cst>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32, memory_order = #omp<memoryorderkind acquire>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32, memory_order = #omp<memoryorderkind relaxed>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomic_read_accept_2 {
            input: r#"llvm.func @omp_atomic_read_complex(){


    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x !llvm.struct<(f32, f32)> {bindc_name = "ib"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(f32, f32)> {bindc_name = "ia"} : (i64) -> !llvm.ptr
    omp.atomic.read %1 = %3 : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_read_complex() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x !llvm.struct<(f32, f32)> {bindc_name = "ib"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(f32, f32)> {bindc_name = "ia"} : (i64) -> !llvm.ptr
    omp.atomic.read %1 = %3 : !llvm.ptr, !llvm.ptr, !llvm.struct<(f32, f32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_read_complex", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.struct<(f32, f32)>}> {bindc_name = "ib"} : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = !llvm.struct<(f32, f32)>}> {bindc_name = "ia"} : (i64) -> !llvm.ptr
    "omp.atomic.read"(%3, %1) <{element_type = !llvm.struct<(f32, f32)>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

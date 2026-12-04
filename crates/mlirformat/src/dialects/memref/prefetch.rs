#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;

/// `memref.prefetch %m[%i, ..], read|write, locality<3>, data|instr {attrs} : t` (MemRefOps.cpp)
#[mlir::op(
    "memref.prefetch",
    custom,
    effects(write(operand = 0)),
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
    ),
    verifier
)]
pub struct PrefetchOp<'a> {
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
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for PrefetchOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Attribute::Bool(write), Attribute::Bool(data), Ok(hint)) = (&self.is_write, &self.is_data_cache, self.locality_hint.int()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "], {}, locality<{hint}>, {}", if *write { "write" } else { "read" }, if *data { "data" } else { "instr" })?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for PrefetchOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for PrefetchOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (memref, indices) = subscript(p)?;
        p.expect(",")?;
        let is_write = match p.ident()? {
            "read" => false,
            "write" => true,
            _ => return p.err("rw specifier has to be 'read' or 'write'"),
        };
        p.expect(",")?;
        p.expect_lit("locality")?;
        p.expect("<")?;
        p.ws();
        let hint: i64 = p.number()?;
        p.expect(">")?;
        p.expect(",")?;
        let is_data_cache = match p.ident()? {
            "data" => true,
            "instr" => false,
            _ => return p.err("cache type has to be 'data' or 'instr'"),
        };
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let (__memref, __indices, __is_write, __locality_hint, __is_data_cache, __memref_ty, __indices_ty, __attrs, __loc,) = (memref, indices, Attribute::Bool(is_write), Attribute::of_int(hint.into(), Type::int(32)), Attribute::Bool(is_data_cache), memref_ty, Type::Index, attrs, p.opt_loc()?,);
        let op = PrefetchOp { is_write: __is_write, locality_hint: __locality_hint, is_data_cache: __is_data_cache, ..Default::default() };
        let state = PrefetchOp::state(p, PrefetchOpParts { memref: __memref, indices: __indices, memref_ty: __memref_ty, indices_ty: __indices_ty }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for PrefetchOp<'a> {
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
        accept prefetch_accept_0 {
            input: r#"func.func @prefetch_from_memref(%input: memref<4x8xf32>, %row: index, %col: index) {
  memref.prefetch %input[%row, %col], read, locality<3>, data : memref<4x8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @prefetch_from_memref(%arg0: memref<4x8xf32>, %arg1: index, %arg2: index) {
    memref.prefetch %arg0[%arg1, %arg2], read, locality<3>, data : memref<4x8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, index, index) -> (), sym_name = "prefetch_from_memref"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: index, %arg2: index):
    "memref.prefetch"(%arg0, %arg1, %arg2) <{isDataCache = true, isWrite = false, localityHint = 3 : i32}> : (memref<4x8xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_1 {
            input: r#"func.func @func_with_prefetch(%arg0: memref<4x8xf32>) {
  %c0 = arith.constant 0 : index
  memref.prefetch %arg0[%c0, %c0], read, locality<1>, data : memref<4x8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @func_with_prefetch(%arg0: memref<4x8xf32>) {
    %c0 = arith.constant 0 : index
    memref.prefetch %arg0[%c0, %c0], read, locality<1>, data : memref<4x8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>) -> (), sym_name = "func_with_prefetch"}> ({
  ^bb0(%arg0: memref<4x8xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "memref.prefetch"(%arg0, %0, %0) <{isDataCache = true, isWrite = false, localityHint = 1 : i32}> : (memref<4x8xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept prefetch_accept_2 {
            input: r#"func.func @fold_prefetch_expand_shape(%src: memref<32xf32>, %i0: index, %i1: index) {
  %expand = memref.expand_shape %src [[0, 1]] output_shape [4, 8] : memref<32xf32> into memref<4x8xf32>
  memref.prefetch %expand[%i0, %i1], read, locality<2>, data : memref<4x8xf32>
  return
}
"#,
            custom: r#"module {
  func.func @fold_prefetch_expand_shape(%arg0: memref<32xf32>, %arg1: index, %arg2: index) {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [4, 8] : memref<32xf32> into memref<4x8xf32>
    memref.prefetch %expand_shape[%arg1, %arg2], read, locality<2>, data : memref<4x8xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32xf32>, index, index) -> (), sym_name = "fold_prefetch_expand_shape"}> ({
  ^bb0(%arg0: memref<32xf32>, %arg1: index, %arg2: index):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 4, 8>}> : (memref<32xf32>) -> memref<4x8xf32>
    "memref.prefetch"(%0, %arg1, %arg2) <{isDataCache = true, isWrite = false, localityHint = 2 : i32}> : (memref<4x8xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify prefetch_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, index, index) -> (), sym_name = "prefetch_from_memref"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: index, %arg2: index):
    "memref.prefetch"(%arg0) <{isDataCache = true, isWrite = false, localityHint = 3 : i32}> : (memref<4x8xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.prefetch' op invalid number of indices for accessed memref, expected 2 but got 0"#,
        }
    }
}

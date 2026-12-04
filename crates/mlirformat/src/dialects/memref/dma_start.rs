#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `memref.dma_start %src[..], %dst[..], %n, %tag[..][, %stride, %per] {attrs} : src, dst, tag`
/// (MemRefOps.cpp): one operand list, split by the ranks of the three memrefs
#[mlir::op(
    "memref.dma_start",
    custom,
    types("operands" = Tp::Not(&Tp::Token)),
    verifier
)]
pub struct DmaStartOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for DmaStartOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (vs, ts) = (&self.operands, &self.operands_ty);
        let split = || -> Option<_> {
            let src = rank(ts.first()?)?;
            let dst_at = 1 + src;
            let dst = rank(ts.get(dst_at)?)?;
            let n_at = dst_at + 1 + dst;
            let tag_at = n_at + 1;
            let tag = rank(ts.get(tag_at)?)?;
            let end = tag_at + 1 + tag;
            (vs.len() == end || vs.len() == end + 2).then_some([0, dst_at, n_at, tag_at, end])
        };
        let Some([_, dst_at, n_at, tag_at, end]) = split() else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        let sub = |p: &mut Printer<'_, '_, 'a, O>, at: usize, upto: usize| -> fmt::Result {
            p.value(vs[at])?;
            p.write_char('[')?;
            p.values(&vs[at + 1..upto], ", ")?;
            p.write_char(']')
        };
        sub(p, 0, dst_at)?;
        p.write_str(", ")?;
        sub(p, dst_at, n_at)?;
        p.write_str(", ")?;
        p.value(vs[n_at])?;
        p.write_str(", ")?;
        sub(p, tag_at, end)?;
        if vs.len() > end {
            p.write_str(", ")?;
            p.values(&vs[end..], ", ")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}, {}", ts[0], ts[dst_at], ts[tag_at])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for DmaStartOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for DmaStartOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let src = subscript(p)?;
        p.expect(",")?;
        let dst = subscript(p)?;
        p.expect(",")?;
        let n = p.value()?;
        p.expect(",")?;
        let tag = subscript(p)?;
        let stride = if p.eat(",") { p.values()? } else { Vec::new() };
        if !stride.is_empty() && stride.len() != 2 {
            return p.err("expected two stride related operands");
        }
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let tys = p.types()?;
        let [src_ty, dst_ty, tag_ty]: [Type<'_>; 3] = match tys.try_into() {
            Ok(t) => t,
            Err(_) => return p.err("fewer/more types expected"),
        };
        let (mut operands, mut operands_ty) = (Vec::new(), Vec::new());
        for (i, ((v, idx), t)) in [(src, src_ty), (dst, dst_ty), (tag, tag_ty)].into_iter().enumerate() {
            if i == 2 {
                operands.push(n);
                operands_ty.push(Type::Index);
            }
            operands.push(v);
            operands_ty.push(t);
            operands_ty.extend(idx.iter().map(|_| Type::Index));
            operands.extend(idx);
        }
        operands_ty.extend(stride.iter().map(|_| Type::Index));
        operands.extend(stride);
        let (__operands, __operands_ty, __attrs, __loc,) = (operands, operands_ty, attrs, p.opt_loc()?,);
        let op = DmaStartOp { ..Default::default() };
        let state = DmaStartOp::state(p, DmaStartOpParts { operands: __operands, operands_ty: __operands_ty }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for DmaStartOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).len() < 4 {
                return Err("expected at least 4 operands".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dma_start_accept_0 {
            input: r#"func.func @dma_start_flatten_src_and_dst(
    %src: memref<4x8xf32>,
    %dst: memref<2x16xf32, 1>,
    %tag: memref<1xi32>,
    %num_elements: index,
    %src_row: index,
    %src_col: index,
    %dst_row: index,
    %dst_col: index) {
  %c0 = arith.constant 0 : index
  memref.dma_start %src[%src_row, %src_col], %dst[%dst_row, %dst_col], %num_elements, %tag[%c0] : memref<4x8xf32>, memref<2x16xf32, 1>, memref<1xi32>
  return
}
"#,
            custom: r#"module {
  func.func @dma_start_flatten_src_and_dst(%arg0: memref<4x8xf32>, %arg1: memref<2x16xf32, 1>, %arg2: memref<1xi32>, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index) {
    %c0 = arith.constant 0 : index
    memref.dma_start %arg0[%arg4, %arg5], %arg1[%arg6, %arg7], %arg3, %arg2[%c0] : memref<4x8xf32>, memref<2x16xf32, 1>, memref<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, memref<2x16xf32, 1>, memref<1xi32>, index, index, index, index, index) -> (), sym_name = "dma_start_flatten_src_and_dst"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: memref<2x16xf32, 1>, %arg2: memref<1xi32>, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "memref.dma_start"(%arg0, %arg4, %arg5, %arg1, %arg6, %arg7, %arg3, %arg2, %0) : (memref<4x8xf32>, index, index, memref<2x16xf32, 1>, index, index, index, memref<1xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_start_accept_1 {
            input: r#"func.func @fold_dma_start_collapse_shape_src(
    %src : memref<4x8xf32>, %dst : memref<8xf32, 1>, %tag : memref<1xi32>,
    %idx : index) {
  %c0 = arith.constant 0 : index
  %num_elements = arith.constant 8 : index
  %collapse = memref.collapse_shape %src [[0, 1]] : memref<4x8xf32> into memref<32xf32>
  memref.dma_start %collapse[%idx], %dst[%c0], %num_elements, %tag[%c0] : memref<32xf32>, memref<8xf32, 1>, memref<1xi32>
  return
}
"#,
            custom: r#"module {
  func.func @fold_dma_start_collapse_shape_src(%arg0: memref<4x8xf32>, %arg1: memref<8xf32, 1>, %arg2: memref<1xi32>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %collapse_shape = memref.collapse_shape %arg0 [[0, 1]] : memref<4x8xf32> into memref<32xf32>
    memref.dma_start %collapse_shape[%arg3], %arg1[%c0], %c8, %arg2[%c0] : memref<32xf32>, memref<8xf32, 1>, memref<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, memref<8xf32, 1>, memref<1xi32>, index) -> (), sym_name = "fold_dma_start_collapse_shape_src"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: memref<8xf32, 1>, %arg2: memref<1xi32>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "memref.collapse_shape"(%arg0) <{reassociation = [[0, 1]]}> : (memref<4x8xf32>) -> memref<32xf32>
    "memref.dma_start"(%2, %arg3, %arg1, %0, %1, %arg2, %0) : (memref<32xf32>, index, memref<8xf32, 1>, index, index, memref<1xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_start_accept_2 {
            input: r#"func.func @fold_dma_start_collapse_shape_dst(
    %src : memref<8xf32>, %dst : memref<4x8xf32, 1>, %tag : memref<1xi32>,
    %idx : index) {
  %c0 = arith.constant 0 : index
  %num_elements = arith.constant 8 : index
  %collapse = memref.collapse_shape %dst [[0, 1]] : memref<4x8xf32, 1> into memref<32xf32, 1>
  memref.dma_start %src[%c0], %collapse[%idx], %num_elements, %tag[%c0] : memref<8xf32>, memref<32xf32, 1>, memref<1xi32>
  return
}
"#,
            custom: r#"module {
  func.func @fold_dma_start_collapse_shape_dst(%arg0: memref<8xf32>, %arg1: memref<4x8xf32, 1>, %arg2: memref<1xi32>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %collapse_shape = memref.collapse_shape %arg1 [[0, 1]] : memref<4x8xf32, 1> into memref<32xf32, 1>
    memref.dma_start %arg0[%c0], %collapse_shape[%arg3], %c8, %arg2[%c0] : memref<8xf32>, memref<32xf32, 1>, memref<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xf32>, memref<4x8xf32, 1>, memref<1xi32>, index) -> (), sym_name = "fold_dma_start_collapse_shape_dst"}> ({
  ^bb0(%arg0: memref<8xf32>, %arg1: memref<4x8xf32, 1>, %arg2: memref<1xi32>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "memref.collapse_shape"(%arg1) <{reassociation = [[0, 1]]}> : (memref<4x8xf32, 1>) -> memref<32xf32, 1>
    "memref.dma_start"(%arg0, %0, %2, %arg3, %1, %arg2, %0) : (memref<8xf32>, index, memref<32xf32, 1>, index, index, memref<1xi32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dma_start_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>, memref<2x16xf32, 1>, memref<1xi32>, index, index, index, index, index) -> (), sym_name = "dma_start_flatten_src_and_dst"}> ({
  ^bb0(%arg0: memref<4x8xf32>, %arg1: memref<2x16xf32, 1>, %arg2: memref<1xi32>, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "memref.dma_start"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.dma_start' op expected at least 4 operands"#,
        }
    }
}

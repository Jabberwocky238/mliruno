use super::*;

use mlircontext::Attr;

use super::common::{position_attr, position_of};

/// `llvm.indirectbr %addr : t, [ ^bb(..), .. ] attr-dict`（各后继一行）。手写：上游格式里有 `custom<IndirectBrOpSucessors>`。
#[mlir::op(
    "llvm.indirectbr",
    traits(Pure, IsTerminator, LLVM_AnyPointer(addr), AnyType(succ_operands), DenseI32ArrayAttr(indbr_operand_segments))
)]
pub struct IndirectBrOp {
    pub addr: ValueId,
    #[name = "succOperands"]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attr,
    pub successors: Vec<BlockId>,
}

impl<'a> IRParse<'a> for IndirectBrOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let addr = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, addr, ty);
        p.expect(",")?;
        p.expect("[")?;
        let (mut successors, mut succ_operands, mut segments) = (Vec::new(), Vec::new(), Vec::new());
        if !p.eat("]") {
            loop {
                let (b, vs) = p.successor_typed_args(ssa)?;
                successors.push(b);
                segments.push(vs.len() as i64);
                succ_operands.extend(vs);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        let attrs = p.opt_dict()?;
        Ok(IndirectBrOp { addr, succ_operands, indbr_operand_segments: position_attr(ssa.cfg().interners(), &segments, 32), successors, attrs })
    }
}

impl IRPrint for IndirectBrOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = alloc::format!(" {} : {}, [", p.value(self.addr), Printer::type_text(ssa.cfg().interners(), ssa.value(self.addr).ty()));
        let sizes = position_of(ssa.cfg().interners(), self.indbr_operand_segments);
        let mut at = 0;
        for (i, b) in self.successors.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            if i > 0 {
                out.push(',');
            }
            out.push_str(&p.newline(0));
            out.push_str(&p.successor_typed_args(ssa, *b, &self.succ_operands[at..at + n]));
            at += n;
        }
        if !self.successors.is_empty() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}

use super::*;

use super::common::{parse_successor, position_attr, position_of, print_successor};

/// `llvm.indirectbr %addr : t, [ ^bb(..), .. ] attr-dict`（各后继一行）。手写：上游格式里有 `custom<IndirectBrOpSucessors>`。
#[mlir::op(
    "llvm.indirectbr",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, LLVM_AnyPointer(addr), AnyType(succ_operands), DenseI32ArrayAttr(indbr_operand_segments))
)]
pub struct IndirectBrOp {
    pub addr: ValueId,
    #[name = "succOperands"]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'static>,
    pub successors: Vec<BlockId>,
}

impl<'a> IRParse<'a> for IndirectBrOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let addr = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?.into_static();
        p.typed(ssa, addr, ty);
        p.expect(",")?;
        p.expect("[")?;
        let (mut successors, mut succ_operands, mut segments) = (Vec::new(), Vec::new(), Vec::new());
        if !p.eat("]") {
            loop {
                let (b, vs) = parse_successor(p, ssa)?;
                successors.push(b);
                segments.push(vs.len() as i64);
                succ_operands.extend(vs);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(IndirectBrOp { addr, succ_operands, indbr_operand_segments: position_attr(&segments, 32), successors, attrs })
    }
}

impl IRPrint for IndirectBrOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = alloc::format!(" {} : {}, [", p.value(self.addr), ssa.value(self.addr).ty());
        let sizes = position_of(&self.indbr_operand_segments);
        let mut at = 0;
        for (i, b) in self.successors.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            if i > 0 {
                out.push(',');
            }
            out.push_str(&p.newline(0));
            out.push_str(&print_successor(p, ssa, *b, &self.succ_operands[at..at + n]));
            at += n;
        }
        if !self.successors.is_empty() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}

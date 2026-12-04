#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BranchConditional %c [1, 2], ^bb1(%x : i32), ^bb2`
#[mlir::op("spirv.BranchConditional", custom, traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects())]
pub struct BranchConditionalOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[slot(true_target_operands_ty, name = "trueTargetOperands")]
    pub true_target_operands: Vec<crate::ValueId>,
    #[slot(false_target_operands_ty, name = "falseTargetOperands")]
    pub false_target_operands: Vec<crate::ValueId>,
    pub branch_weights: Option<Attribute<'a>>,
    #[successor(name = "trueTarget")]
    pub true_target: crate::BlockId,
    #[successor(name = "falseTarget")]
    pub false_target: crate::BlockId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
    pub true_target_operands_ty: Vec<crate::Type<'a>>,
    pub false_target_operands_ty: Vec<crate::Type<'a>>,
}

impl crate::common::Print for BranchConditionalOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let weights: Option<Option<Vec<&str>>> = match &self.branch_weights {
            None => Some(None),
            Some(Attribute::Array(ws)) => ws.iter().map(|w| if let Attribute::Int { lit, .. } = w { Some(&**lit) } else { None }).collect::<Option<Vec<_>>>().map(Some),
            Some(_) => None,
        };
        let (Some(weights), true) = (weights, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        if let Some(ws) = weights {
            write!(p, " [{}]", ws.join(", "))?;
        }
        p.write_str(", ")?;
        write_successor(p, self.true_target, &self.true_target_operands, &self.true_target_operands_ty)?;
        p.write_str(", ")?;
        write_successor(p, self.false_target, &self.false_target_operands, &self.false_target_operands_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for BranchConditionalOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        let mut branch_weights = None;
        if p.eat("[") {
            let t = i32(p.attr()?);
            p.expect(",")?;
            let f = i32(p.attr()?);
            p.expect("]")?;
            branch_weights = Some(Attribute::Array(alloc::vec![t, f]));
        }
        p.expect(",")?;
        let (true_target, true_target_operands, true_target_operands_ty) = successor(p)?;
        p.expect(",")?;
        let (false_target, false_target_operands, false_target_operands_ty) = successor(p)?;
        let op = BranchConditionalOp {
            condition,
            true_target_operands,
            false_target_operands,
            branch_weights,
            true_target,
            false_target,
            condition_ty: crate::Type::I1,
            true_target_operands_ty,
            false_target_operands_ty,
            attrs: Vec::new(),
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

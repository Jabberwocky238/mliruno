use alloc::vec::Vec;
use core::sync::atomic::AtomicU32;
use mlirformat::{cf, llvm};

use crate::patterns;
use mlirformat::Attribute;

use crate::unescape;
use crate::{BlockId, ConversionRewriter, OpId, ValueId};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;

pub struct CfToLlvm;

#[patterns(converter)]
impl CfToLlvm {
    fn converted_block(cr: &mut ConversionRewriter<'_, '_, '_>, block: BlockId, expected: &[mlirformat::Type<'_>]) -> Option<BlockId> {
        if cr.rw.body.types(&cr.rw.body[block].args) == expected {
            return Some(block);
        }
        let tc = cr.type_converter()?;
        let sig = tc.block_signature(cr.rw.body, block)?;
        if sig.converted_types() != expected {
            return None;
        }
        let current = cr.current;
        Some(cr.apply_signature_conversion(block, &sig, current))
    }

    fn flatten(operands: &[Vec<ValueId>]) -> Vec<ValueId> {
        operands.iter().flatten().copied().collect()
    }

    #[convert(cf::Br)]
    fn br<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: cf::Br<'a>) -> bool {
        let flat = Self::flatten(operands);
        let types = cr.rw.body.types(&flat);
        let dest = cr.rw.body[op].successors()[0];
        let Some(dest) = Self::converted_block(cr, dest, &types) else { return false };
        let br = llvm::BrOp { dest_operands: flat, dest_operands_ty: types, dest, attrs: cr.rw.body.discardable(op), ..Default::default() };
        cr.replace_by(op, br);
        true
    }

    #[convert(cf::CondBr)]
    fn cond_br<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], cond_br: cf::CondBr<'a>) -> bool {
        let b = &*cr.rw.body;
        let (tr, fr) = (b.successor_operands(op, 0).expect("cond_br"), b.successor_operands(op, 1).expect("cond_br"));
        let (t, f) = (Self::flatten(&operands[tr]), Self::flatten(&operands[fr]));
        let [cond] = operands[0][..] else { return false };
        let discardable = b.discardable(op);
        let (tt, ft) = (cr.rw.body.types(&t), cr.rw.body.types(&f));
        let td = cr.rw.body[op].successors()[0];
        let Some(td) = Self::converted_block(cr, td, &tt) else { return false };
        let fd = cr.rw.body[op].successors()[1];
        let Some(fd) = Self::converted_block(cr, fd, &ft) else { return false };
        let br = llvm::CondBrOp {
            condition: cond,
            true_dest_operands: t,
            false_dest_operands: f,
            branch_weights: cond_br.branch_weights.map(|w| Attribute::dense_i32(&w)),
            true_dest: td,
            false_dest: fd,
            condition_ty: mlirformat::Type::int(1),
            true_dest_operands_ty: tt,
            false_dest_operands_ty: ft,
            attrs: discardable,
            ..Default::default()
        };
        cr.replace_by(op, br);
        true
    }

    #[convert(cf::Switch)]
    fn switch<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], switch: cf::Switch<'a>) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let b = &*cr.rw.body;
        let n = b[op].successors().len();
        let ranges: Vec<_> = (0..n).map(|i| b.successor_operands(op, i).expect("switch")).collect();
        let groups: Vec<Vec<ValueId>> = ranges.iter().map(|r| ops[r.clone()].to_vec()).collect();
        let mut dests = Vec::new();
        for (i, g) in groups.iter().enumerate() {
            let s = cr.rw.body[op].successors()[i];
            let types = cr.rw.body.types(g);
            let Some(d) = Self::converted_block(cr, s, &types) else { return false };
            dests.push(d);
        }
        let segs: Vec<usize> = groups[1..].iter().map(Vec::len).collect();
        let case_operands: Vec<ValueId> = groups[1..].concat();
        let b = &*cr.rw.body;
        let sw = llvm::SwitchOp {
            value: ops[0],
            value_ty: b[ops[0]].ty.clone(),
            default_operands_ty: b.types(&groups[0]),
            case_operands_ty: b.types(&case_operands),
            default_operands: groups[0].clone(),
            case_operands,
            case_values: switch.case_values,
            case_operand_segments: Attribute::dense_i32(&segs),
            default_destination: dests[0],
            case_destinations: dests[1..].to_vec(),
            ..Default::default()
        };
        cr.replace_by(op, sw);
        true
    }

    pub fn assert<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], assert: &cf::Assert<'a>, counter: &AtomicU32) -> bool {
        let [arg] = operands[0][..] else { return false };
        let Some(module) = cr.module_of(op) else { return false };
        let loc = cr.rw.body[op].loc().clone();
        let msg = unescape(&assert.msg);
        let block = cr.rw.body[op].parent.expect("placed");
        let at = cr.rw.ip.and_then(|ip| ip.before).unwrap_or(op);
        let cont = cr.rw.split_block(block, at);
        let region = cr.rw.body[block].parent.expect("in region");
        let failure = cr.rw.create_block(region, &[]);
        if cr.print_str_call(module, "assert_msg", &msg, "puts", counter).is_none() {
            return false;
        }
        if cr.llvm_func(module, "abort", Vec::new(), LlvmType::void(), false).is_none() {
            return false;
        }
        cr.llvm_call("abort", &[], &[]);
        cr.rw.emit(llvm::UnreachableOp { loc: loc.clone(), ..Default::default() });
        cr.rw.set_end(block);
        cr.rw.emit(llvm::CondBrOp { condition: arg, true_dest: cont, false_dest: failure, condition_ty: mlirformat::Type::int(1), loc, ..Default::default() });
        cr.erase(op);
        true
    }
}

pub struct AssertLowering<'c>(pub &'c AtomicU32);

impl crate::ConversionPattern for AssertLowering<'_> {
    fn name(&self) -> &str {
        "AssertOpLowering"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        Some(mlirpass::op_key!(mlirformat::cf::Assert))
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(assert) = cr.rw.body[op].typed::<cf::Assert>().cloned() else { return false };
        CfToLlvm::assert(cr, op, operands, &assert, self.0)
    }
}

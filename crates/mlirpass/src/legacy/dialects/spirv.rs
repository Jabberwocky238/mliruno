use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::interfaces::control_flow_interfaces::BranchOpInterface;
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::types::SuccessorOperands;
use mlirformat::interfaces::Implementations;
use mlirformat::interfaces::call_interfaces::{ArgAndResultAttrsOpInterface, CallOpInterface, CallableOpInterface};
use mlirformat::interfaces::types::{Callable, Operand};
use mlirformat::spirv::{AddressOfOp, BranchConditionalOp, BranchOp, ConstantOp, FuncOp, FunctionCallOp, KillOp, LoopOp, ReturnOp, ReturnValueOp, SelectionOp, SwitchOp};
use mlirformat::{Attribute, Const, ShapedKind, Signedness, Type};

use crate::control_flow::{case_successor, group_successor, successor_block_argument};
use crate::{arg_and_result_attrs, asm_result_names_only, BlockId, Body, BodyCx, Dialect, DialectInliner, OpId, RegionId, ValueId};

pub struct SpirvDialect;

impl Dialect for SpirvDialect {
    fn namespace(&self) -> &str {
        "spirv"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::SpirvCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, ConstantOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, AddressOfOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, BranchOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, BranchConditionalOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, SwitchOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, FunctionCallOp: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, FuncOp: ArgAndResultAttrsOpInterface, CallableOpInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(self)
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for ConstantOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], &constant_name(&self.value, &self.constant));
    }

    asm_result_names_only!();
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for AddressOfOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        if let Attribute::SymbolRef(path) = &self.variable
            && let Some(leaf) = path.last()
        {
            set_name_fn(b[op].results[0], &format!("{}_addr", leaf.trim_matches('"')));
        }
    }

    asm_result_names_only!();
}

impl<'a> BranchOpInterface<'a, BodyCx> for BranchOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, _: u32) -> SuccessorOperands<'a> {
        group_successor(self, 0)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Some(self.target)
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for BranchConditionalOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        group_successor(self, 1 + index as usize)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Body::selector_of(&operands[0]).map(|v| if v & 1 == 1 { self.true_target } else { self.false_target })
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for SwitchOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        if index == 0 {
            return group_successor(self, 1);
        }
        case_successor(self, 2, &self.case_operand_segments, "case_operand_segments", index as usize - 1)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let Some(cases) = self.literals.as_ref().and_then(|a| Const::try_from(a).ok()) else { return Some(self.default_target) };
        let v = Body::selector_of(&operands[0])?;
        let n = cases.ty.element_count().unwrap_or(0);
        Some((0..n).find(|i| cases.at(*i).int().is_some_and(|x| x.signed() == v)).map_or(self.default_target, |i| self.targets[i]))
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

arg_and_result_attrs!(FunctionCallOp, FuncOp);

impl<'a> CallOpInterface<'a, BodyCx> for FunctionCallOp<'a> {
    fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
        crate::calls::symbol_callee(&self.callee).unwrap_or(Callable::Symbol(Vec::new()))
    }

    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Symbol(path) = callee {
            self.callee = Attribute::SymbolRef(path.into());
        }
    }

    fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
        self.arguments.clone()
    }

    fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        (0..self.arguments.len()).map(|i| (op, i)).collect()
    }

    fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        self.resolve_callable(b, op)
    }

    fn resolve_callable(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        let Attribute::SymbolRef(path) = &self.callee else { return None };
        b.lookup_nearest(op, path)
    }
}

impl<'a> CallableOpInterface<'a, BodyCx> for FuncOp<'a> {
    fn get_callable_region(&self, _: &Body<'a>, _: OpId) -> Option<RegionId> {
        Some(self.body)
    }

    fn get_argument_types(&self, _: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        match &self.function_type {
            Attribute::Type(Type::Function(f)) => f.inputs.to_vec(),
            _ => Vec::new(),
        }
    }

    fn get_result_types(&self, _: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        match &self.function_type {
            Attribute::Type(Type::Function(f)) => f.results.to_vec(),
            _ => Vec::new(),
        }
    }
}

impl DialectInliner for SpirvDialect {
    fn legal_call(&self, _: &Body<'_>, _: OpId, _: OpId) -> bool {
        true
    }

    fn legal_region(&self, b: &Body<'_>, dest: RegionId) -> bool {
        let parent = &b[b[dest].parent];
        parent.typed::<FuncOp>().is_some() || parent.typed::<SelectionOp>().is_some() || parent.typed::<LoopOp>().is_some()
    }

    fn legal_op(&self, b: &Body<'_>, op: OpId) -> bool {
        let is_return = |t: OpId| b[t].typed::<ReturnOp>().is_some() || b[t].typed::<ReturnValueOp>().is_some();
        let returns = |r: RegionId| b[r].blocks.iter().any(|blk| b.last_op(*blk).is_some_and(is_return));
        let structured = b[op].typed::<SelectionOp>().is_some() || b[op].typed::<LoopOp>().is_some();
        if structured && b[op].regions().first().is_some_and(|r| returns(*r)) {
            return false;
        }
        b[op].typed::<KillOp>().is_none()
    }

    fn branch_terminator(&self, b: &mut Body<'_>, op: OpId, dest: BlockId) {
        let target_operands = if b[op].typed::<ReturnOp>().is_some() {
            Vec::new()
        } else if let Some(r) = b[op].typed::<ReturnValueOp>() {
            alloc::vec![r.value]
        } else {
            return;
        };
        let target_operands_ty = target_operands.iter().map(|v| b[*v].ty.clone()).collect();
        let loc = b[op].loc();
        let br = b.emit(BranchOp::new(target_operands, dest, target_operands_ty));
        b[br].set_loc(loc);
        b.insert_before(br, op);
        b.erase(op);
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[ValueId]) {
        let Some(r) = b[op].typed::<ReturnValueOp>() else { return };
        let v = r.value;
        b.replace_all_uses(results[0], v);
    }
}

/// The name `spirv.Constant` gives its result: `cst<value>_<type>`, `true`, `false`, …
fn constant_name(value: &Attribute<'_>, ty: &Type<'_>) -> Cow<'static, str> {
    let mut name = String::from("cst");
    let int = Const::try_from(value).ok().filter(|c| !c.elements).and_then(|c| c.as_int());
    if let (Some(i), Type::Integer { signedness, width }) = (int, ty) {
        if *width == 1 {
            return Cow::Borrowed(if i.is_zero() { "false" } else { "true" });
        }
        name += &match signedness {
            Signedness::Unsigned => format!("{}", i.unsigned()),
            _ => format!("{}", i.signed()),
        };
    }
    if matches!(ty, Type::Integer { .. } | Type::Float(_)) {
        name += &format!("_{ty}");
    }
    if let Type::Shaped(s) = ty
        && s.kind == ShapedKind::Vector
    {
        name += &format!("_vec_{}", s.dims().and_then(|d| d.first().copied()).unwrap_or_default());
        if matches!(*s.elem, Type::Integer { .. } | Type::Float(_)) {
            name += &format!("x{}", s.elem);
        }
    }
    Cow::Owned(name)
}

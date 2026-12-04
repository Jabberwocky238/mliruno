use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::call_interfaces::{ArgAndResultAttrsOpInterface, CallOpInterface, CallableOpInterface};
use mlirformat::interfaces::control_flow_interfaces::BranchOpInterface;
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use mlirformat::interfaces::types::{Callable, EffectInstance, Operand, Speculatability, SuccessorOperands};
use mlirformat::interfaces::Implementations;
use mlirformat::llvm::{AddressOfOp, AllocaOp, AtomicOrdering, BlockTagOp, BrOp, CallOp, CondBrOp, ConstantOp, IndirectBrOp, InlineAsmOp, InvokeOp, LLVMFuncOp, LoadOp, MetadataAsValueOp, PoisonOp, ReturnOp, SDivOp, StoreOp, SwitchOp, UDivOp, UndefOp, VaStartOp, ZeroOp};
use mlirformat::{Attribute, EffectKind, Extended, Type};

use crate::calls::symbol_callee;
use crate::control_flow::{case_successor, group_successor, successor_block_argument};
use crate::{arg_and_result_attrs, BlockId, Body, BodyCx, Dialect, OpId, RegionId, ValueId};

pub struct LlvmDialect;

impl Dialect for LlvmDialect {
    fn namespace(&self) -> &str {
        "llvm"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::LlvmCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, LoadOp: MemoryEffectOpInterface);
        mlirformat::implement!(i, BodyCx, StoreOp: MemoryEffectOpInterface);
        mlirformat::implement!(i, BodyCx, InlineAsmOp: MemoryEffectOpInterface);
        mlirformat::implement!(i, BodyCx, UDivOp: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, SDivOp: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, BrOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, CondBrOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, InvokeOp: BranchOpInterface, ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, SwitchOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, IndirectBrOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, CallOp: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, LLVMFuncOp: ArgAndResultAttrsOpInterface, CallableOpInterface);
    }

    fn inliner(&self) -> Option<&dyn crate::DialectInliner> {
        Some(self)
    }

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let d = &b[op];
        if let Some(z) = d.typed::<ZeroOp>() {
            return Some(match &z.res {
                t @ (Type::Integer { .. } | Type::Index) => Attribute::Int { lit: "0".into(), ty: Some(t.clone()) },
                t @ Type::Float(_) => Attribute::Float { lit: "0.000000e+00".into(), ty: Some(t.clone()) },
                _ => ext("llvm.zero"),
            });
        }
        if d.typed::<UndefOp>().is_some() {
            return Some(ext("llvm.undef"));
        }
        if d.typed::<PoisonOp>().is_some() {
            return Some(ext("llvm.poison"));
        }
        if let Some(a) = d.typed::<AddressOfOp>() {
            return Some(a.global_name.clone());
        }
        if let Some(m) = d.typed::<MetadataAsValueOp>() {
            return Some(m.metadata.clone());
        }
        d.typed::<ConstantOp>().map(|c| c.value.clone())
    }
}

/// The attribute `#name` of the llvm dialect
fn ext<'a>(name: &str) -> Attribute<'a> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: String::from(name).into(), body: None, params: Vec::new() }), ty: None }
}

/// Whether an access is volatile or atomic beyond `unordered`, so synchronizes with others
fn synchronizing(volatile_: bool, ordering: Option<AtomicOrdering>) -> bool {
    volatile_ || ordering.is_some_and(|o| !matches!(o, AtomicOrdering::NotAtomic | AtomicOrdering::Unordered))
}

/// An access `kind`s `addr`, and a synchronizing one reads and writes all else
fn access_effects(kind: EffectKind, addr: ValueId, synchronizing: bool) -> Vec<EffectInstance> {
    let mut out = vec![EffectInstance::on(kind, Some(addr))];
    if synchronizing {
        out.extend([EffectInstance::on(EffectKind::Write, None), EffectInstance::on(EffectKind::Read, None)]);
    }
    out
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for LoadOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        access_effects(EffectKind::Read, self.addr, synchronizing(self.volatile_, self.ordering))
    }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for StoreOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        access_effects(EffectKind::Write, self.addr, synchronizing(self.volatile_, self.ordering))
    }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for InlineAsmOp<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        if self.has_side_effects { vec![EffectInstance::on(EffectKind::Write, None), EffectInstance::on(EffectKind::Read, None)] } else { Vec::new() }
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for UDivOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        if b.int_range(self.rhs).is_some_and(|r| r.unsigned_divisor()) { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
    }
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for SDivOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        if b.int_range(self.rhs).is_some_and(|r| r.signed_divisor()) { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
    }
}

/// `get_successor_block_argument` and `are_types_compatible`, the same for each llvm branch
macro_rules! branch_common {
    () => {
        fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
            successor_block_argument(self, b, op, operand_index)
        }

        fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
            lhs == rhs
        }
    };
}

impl<'a> BranchOpInterface<'a, BodyCx> for BrOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, _: u32) -> SuccessorOperands<'a> {
        group_successor(self, 0)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Some(self.dest)
    }

    branch_common!();
}

impl<'a> BranchOpInterface<'a, BodyCx> for CondBrOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        group_successor(self, 1 + index as usize)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Body::selector_of(&operands[0]).map(|v| if v & 1 == 1 { self.true_dest } else { self.false_dest })
    }

    branch_common!();
}

impl<'a> BranchOpInterface<'a, BodyCx> for InvokeOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        group_successor(self, 1 + index as usize)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        None
    }

    branch_common!();
}

impl<'a> BranchOpInterface<'a, BodyCx> for SwitchOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        if index == 0 {
            return group_successor(self, 1);
        }
        case_successor(self, 2, &self.case_operand_segments, "case_operand_segments", index as usize - 1)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        None
    }

    branch_common!();
}

impl<'a> BranchOpInterface<'a, BodyCx> for IndirectBrOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        case_successor(self, 1, &self.indbr_operand_segments, "indbr_operand_segments", index as usize)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        None
    }

    branch_common!();
}

arg_and_result_attrs!(CallOp, InvokeOp, LLVMFuncOp);

/// The callee of an llvm call: its `callee` symbol, or (an indirect call) its first operand
fn llvm_callee<'a>(callee: &Option<Attribute<'a>>, operands: &[ValueId]) -> Callable<'a> {
    match callee.as_ref().and_then(symbol_callee) {
        Some(c) => c,
        None => operands.first().map_or(Callable::Symbol(Vec::new()), |v| Callable::Value(*v)),
    }
}

/// The operand indices of an llvm call's arguments: its callee operands, less the leading
/// indirect callee
fn llvm_call_args(op: OpId, callee: &Option<Attribute<'_>>, operands: usize) -> Vec<Operand> {
    (usize::from(callee.is_none())..operands).map(|i| (op, i)).collect()
}

macro_rules! llvm_call {
    ($($op:ident),+) => {$(
        impl<'a> CallOpInterface<'a, BodyCx> for $op<'a> {
            fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
                llvm_callee(&self.callee, &self.callee_operands)
            }

            fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
                match callee {
                    Callable::Symbol(path) => self.callee = Some(Attribute::SymbolRef(path.into())),
                    Callable::Value(v) => {
                        if self.callee.take().is_some() {
                            self.callee_operands.insert(0, v);
                        } else if let Some(first) = self.callee_operands.first_mut() {
                            *first = v;
                        }
                    }
                }
            }

            fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
                self.callee_operands[usize::from(self.callee.is_none())..].to_vec()
            }

            fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
                llvm_call_args(op, &self.callee, self.callee_operands.len())
            }

            fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
                self.resolve_callable(b, op)
            }

            fn resolve_callable(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
                match self.get_callable_for_callee(b, op) {
                    Callable::Symbol(path) => b.lookup_nearest(op, &path),
                    Callable::Value(v) => b.def_op(v),
                }
            }
        }
    )+};
}

llvm_call!(CallOp, InvokeOp);

impl<'a> CallableOpInterface<'a, BodyCx> for LLVMFuncOp<'a> {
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

impl crate::DialectInliner for LlvmDialect {
    fn legal_call(&self, b: &Body<'_>, call: OpId, callable: OpId) -> bool {
        const DISALLOWED: [&str; 4] = ["noduplicate", "presplitcoroutine", "returns_twice", "strictfp"];
        let (Some(c), Some(f)) = (b[call].typed::<CallOp>(), b[callable].typed::<LLVMFuncOp>()) else { return false };
        if c.no_inline || f.no_inline {
            return false;
        }
        let vararg = matches!(&f.function_type, Attribute::Type(t) if alloc::format!("{t}").contains("..."));
        if vararg || f.personality.is_some() || f.arg_attrs.is_some() || f.res_attrs.is_some() {
            return false;
        }
        if let Some(Attribute::Array(pass)) = &f.passthrough
            && pass.iter().any(|a| matches!(a, Attribute::Str { lit, .. } if DISALLOWED.contains(&&**lit)))
        {
            return false;
        }
        if !b[f.body].blocks.iter().all(|k| b.last_op(*k).is_some_and(|t| b.has(t, mlirformat::Trait::IsTerminator))) {
            return false;
        }
        const SCOPED: [&str; 4] = ["access_groups", "alias_scopes", "noalias_scopes", "loop_annotation"];
        !b.ops_in(callable).iter().any(|o| b[*o].typed::<AllocaOp>().is_some() || SCOPED.iter().any(|a| b[*o].get(a).is_some()))
    }

    fn legal_region(&self, _: &Body<'_>, _: RegionId) -> bool {
        true
    }

    fn legal_op(&self, b: &Body<'_>, op: OpId) -> bool {
        b[op].typed::<VaStartOp>().is_none() && b[op].typed::<BlockTagOp>().is_none()
    }

    fn branch_terminator(&self, b: &mut Body<'_>, op: OpId, dest: BlockId) {
        let Some(r) = b[op].typed::<ReturnOp>() else { return };
        let (operands, types) = (r.arg.clone(), r.arg_ty.clone());
        let loc = b[op].loc();
        let br = b.emit(BrOp::new(operands, None, dest, types));
        b[br].set_loc(loc);
        b.insert_before(br, op);
        b.erase(op);
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[ValueId]) {
        let Some(r) = b[op].typed::<ReturnOp>() else { return };
        let values = r.arg.clone();
        for (r, v) in results.iter().zip(values) {
            b.replace_all_uses(*r, v);
        }
    }
}

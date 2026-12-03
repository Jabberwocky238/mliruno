use alloc::vec::Vec;

use mlirformat::cf::Br;
use mlirformat::func::{Call, CallIndirect, Constant, FuncOp, Return};
use mlirformat::interfaces::call_interfaces::{ArgAndResultAttrsOpInterface, CallOpInterface, CallableOpInterface};
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::types::{Callable, Operand};
use mlirformat::interfaces::Implementations;
use mlirformat::{Attribute, Type};

use crate::calls::symbol_callee;
use crate::{arg_and_result_attrs, asm_result_names_only, BlockId, Body, BodyCx, Dialect, DialectInliner, OpId, RegionId, ValueId};

pub struct FuncDialect;

impl Dialect for FuncDialect {
    fn namespace(&self) -> &str {
        "func"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, Constant: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, Call: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, CallIndirect: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, FuncOp: ArgAndResultAttrsOpInterface, CallableOpInterface);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        Self::bufferizable_op(name)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(self)
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for Constant<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        set_name_fn(b[op].results[0], "f");
    }

    asm_result_names_only!();
}

arg_and_result_attrs!(Call, FuncOp);

/// The operand references of `op`'s operands `range`
fn operand_refs(op: OpId, range: core::ops::Range<usize>) -> Vec<Operand> {
    range.map(|i| (op, i)).collect()
}

impl<'a> CallOpInterface<'a, BodyCx> for Call<'a> {
    fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
        symbol_callee(&self.callee).unwrap_or(Callable::Symbol(Vec::new()))
    }

    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Symbol(path) = callee {
            self.callee = Attribute::SymbolRef(path.into());
        }
    }

    fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
        self.operands.clone()
    }

    fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        operand_refs(op, 0..self.operands.len())
    }

    fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        self.resolve_callable(b, op)
    }

    fn resolve_callable(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        let Attribute::SymbolRef(path) = &self.callee else { return None };
        b.lookup_nearest(op, path)
    }
}

impl<'a> ArgAndResultAttrsOpInterface<'a, BodyCx> for CallIndirect<'a> {
    fn get_arg_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
        Attribute::Array(Vec::new())
    }

    fn get_res_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
        Attribute::Array(Vec::new())
    }

    fn set_arg_attrs_attr(&mut self, _: Attribute<'a>) {}

    fn set_res_attrs_attr(&mut self, _: Attribute<'a>) {}

    fn remove_arg_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
        Attribute::Array(Vec::new())
    }

    fn remove_res_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
        Attribute::Array(Vec::new())
    }
}

impl<'a> CallOpInterface<'a, BodyCx> for CallIndirect<'a> {
    fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
        Callable::Value(self.callee)
    }

    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Value(v) = callee {
            self.callee = v;
        }
    }

    fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
        self.callee_operands.clone()
    }

    fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        operand_refs(op, 1..1 + self.callee_operands.len())
    }

    fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        self.resolve_callable(b, op)
    }

    fn resolve_callable(&self, b: &Body<'a>, _: OpId) -> Option<OpId> {
        b.def_op(self.callee)
    }
}

impl<'a> CallableOpInterface<'a, BodyCx> for FuncOp<'a> {
    fn get_callable_region(&self, _: &Body<'a>, _: OpId) -> Option<RegionId> {
        Some(self.body)
    }

    fn get_argument_types(&self, _: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        match &self.function_type {
            Type::Function(f) => f.inputs.to_vec(),
            _ => Vec::new(),
        }
    }

    fn get_result_types(&self, _: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        match &self.function_type {
            Type::Function(f) => f.results.to_vec(),
            _ => Vec::new(),
        }
    }
}

impl DialectInliner for FuncDialect {
    fn legal_call(&self, b: &Body<'_>, call: OpId, callable: OpId) -> bool {
        !b[call].typed::<Call>().is_some_and(|c| c.no_inline) && !b[callable].typed::<FuncOp>().is_some_and(|f| f.no_inline)
    }

    fn legal_region(&self, _: &Body<'_>, _: RegionId) -> bool {
        true
    }

    fn legal_op(&self, _: &Body<'_>, _: OpId) -> bool {
        true
    }

    fn branch_terminator(&self, b: &mut Body<'_>, op: OpId, dest: BlockId) {
        let Some(r) = b[op].typed::<Return>() else { return };
        let (operands, types) = (r.operands.clone(), r.types.clone());
        let loc = b[op].loc();
        let br = b.emit(Br::new(dest, operands, types));
        b[br].set_loc(loc);
        b.insert_before(br, op);
        b.erase(op);
    }

    fn replace_with_terminator(&self, b: &mut Body<'_>, op: OpId, results: &[ValueId]) {
        let Some(r) = b[op].typed::<Return>() else { return };
        let operands = r.operands.clone();
        for (r, v) in results.iter().zip(operands) {
            b.replace_all_uses(*r, v);
        }
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::bufferization;
    use alloc::vec::Vec;

    use mlirformat::{Attribute, Error, FunctionType, Type};

    use super::FuncDialect;
    use crate::{buffer_of, buffer_type, bufferize_block_signature, callee, cast_or_realloc, func_arg_attr, func_signature, is_tensor, replace_with_buffers, return_ops, AliasingValue, AnalysisState, Body, BufferRelation, Bufferizable, BufferizationOptions, Def, LayoutMapOption, OpId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};

    struct Func;
    struct Return;
    struct Call;

    impl FuncDialect {
        pub(crate) fn bufferizable_op(name: &str) -> Option<&'static dyn Bufferizable> {
            Some(match name {
                "func.func" => &Func,
                "func.return" => &Return,
                "func.call" => &Call,
                _ => return None,
            })
        }
    }

    impl BufferizationOptions {
        pub(crate) fn function_arg_type<'a>(&self, t: &Type<'a>) -> Type<'a> {
            let Type::Shaped(s) = t else { return Self::tensor_like(t).unwrap_or_else(|| t.clone()) };
            let space = self.default_memory_space(s).flatten();
            match self.function_boundary_layout {
                LayoutMapOption::Identity => Self::identity(s, space),
                _ => Self::fully_dynamic(s, space),
            }
        }

        fn bufferized_arg_type<'a>(&self, b: &Body<'a>, f: OpId, i: usize) -> Type<'a> {
            let t = func_signature(b, f).0[i].clone();
            if !is_tensor(&t) {
                return t;
            }
            let m = self.function_arg_type(&t);
            match (func_arg_attr(b, f, i, "bufferization.buffer_layout"), &m, &t) {
                (Some(layout), Type::Shaped(ms), Type::Shaped(ts)) => {
                    let space = ms.extras.iter().find(|a| !a.is_layout()).cloned();
                    Self::memref(ts, Some(layout.clone()), space)
                }
                _ => m,
            }
        }
    }

    impl Bufferizable for Func {
        fn tensor_semantics(&self, b: &Body<'_>, op: OpId) -> bool {
            let (i, r) = func_signature(b, op);
            i.iter().chain(&r).any(is_tensor) || b[op].regions().iter().any(|r| b[*r].blocks.iter().any(|blk| b[*blk].args.iter().any(|a| is_tensor(&b[*a].ty))))
        }

        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<crate::AliasingOperand> {
            AnalysisState::branch_aliasing_operands(b, v)
        }

        fn unstructured_control_flow(&self, _: &Body<'_>, _: OpId) -> bool {
            true
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let f = b.owner_of(v);
            match b[v].def {
                Def::Arg(blk, i) if b[b[f].regions()[0]].blocks.first() == Some(&blk) => Ok(o.bufferized_arg_type(b, f, i as usize)),
                _ => AnalysisState::unstructured_buffer_type(o, b, v, stack),
            }
        }

        fn writable(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
            let f = b.owner_of(v);
            match b[v].def {
                Def::Arg(blk, i) if b[b[f].regions()[0]].blocks.first() == Some(&blk) => !matches!(func_arg_attr(b, f, i as usize, "bufferization.writable"), Some(Attribute::Bool(false))),
                _ => true,
            }
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let (inputs, results) = func_signature(rw.body, op);
            let args: Vec<Type<'_>> = (0..inputs.len()).map(|i| o.bufferized_arg_type(rw.body, op, i)).collect();
            let rets: Vec<Type<'_>> = results.iter().map(|t| if is_tensor(t) { o.function_arg_type(t) } else { t.clone() }).collect();
            let ty = Attribute::Type(Type::Function(alloc::boxed::Box::new(FunctionType { inputs: args, results: rets.clone() })));
            if rw.body[op].regions().first().is_none_or(|r| rw.body[*r].blocks.is_empty()) {
                rw.modify(op, |b| b[op].set("function_type", ty));
                return Ok(());
            }
            let blocks = rw.body[rw.body[op].regions()[0]].blocks.to_vec();
            for blk in blocks {
                bufferize_block_signature(rw, o, blk)?;
            }
            for r in return_ops(rw.body, op) {
                let operands = rw.body[r].operands().to_vec();
                let mut new = Vec::new();
                rw.set_before(r);
                for (v, t) in operands.iter().zip(&rets) {
                    if !is_tensor(&rw.body[*v].ty) {
                        new.push(*v);
                        continue;
                    }
                    let m = rw.gen_op::<bufferization::ToBufferOp>(&[*v], core::slice::from_ref(t));
                    new.push(rw.body[m].results[0]);
                }
                rw.modify(r, |b| b.set_operands(r, new));
            }
            rw.modify(op, |b| b[op].set("function_type", ty));
            Ok(())
        }
    }

    impl Bufferizable for Return {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn bufferize(&self, _: &mut Rewriter<'_, '_>, _: &BufferizationOptions, _: OpId) -> Result<(), Error> {
            Ok(())
        }
    }

    impl Bufferizable for Call {
        fn reads(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            match callee(b, op) {
                Some(f) if s.func_analyzed(f) => s.func_reads(f, i),
                _ => true,
            }
        }

        fn writes(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
            match callee(b, op) {
                Some(f) if s.func_analyzed(f) => s.func_writes(f, i),
                _ => true,
            }
        }

        fn aliasing_values(&self, s: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            let Some(f) = callee(b, op).filter(|f| s.func_analyzed(*f)) else {
                return b[op].results.iter().filter(|v| is_tensor(&b[**v].ty)).map(|v| AliasingValue::unknown(*v, false)).collect();
            };
            let returns = s.func_aliasing(f, i);
            let equivalent = if returns.len() == 1 { s.func_equivalent(f, returns[0]) } else { None };
            returns
                .into_iter()
                .map(|r| AliasingValue { value: b[op].results[r], relation: if equivalent.is_some() { BufferRelation::Equivalent } else { BufferRelation::Unknown }, definite: equivalent.is_some() })
                .collect()
        }

        fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, _: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
            let Def::Result(op, k) = b[v].def else { return Err(Error("expected a result".into())) };
            let f = callee(b, op).ok_or_else(|| Error("no callee".into()))?;
            let t = func_signature(b, f).1[k as usize].clone();
            Ok(if is_tensor(&t) { o.function_arg_type(&t) } else { t })
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let results = rw.body[op].results.to_vec();
            let mut types = Vec::new();
            for r in &results {
                types.push(if is_tensor(&rw.body[*r].ty) { buffer_type(o, rw.body, *r)? } else { rw.body[*r].ty.clone() });
            }
            let f = callee(rw.body, op).ok_or_else(|| Error("no callee".into()))?;
            let inputs = func_signature(rw.body, f).0;
            let operands = rw.body[op].operands().to_vec();
            let mut new = Vec::new();
            for (k, v) in operands.iter().enumerate() {
                if !is_tensor(&rw.body[*v].ty) {
                    new.push(*v);
                    continue;
                }
                let mut buffer = buffer_of(rw, o, *v)?;
                let want = if is_tensor(&inputs[k]) {
                    let arg = rw.body[rw.body[rw.body[f].regions()[0]].blocks.first().copied().ok_or_else(|| Error("external".into()))?].args[k];
                    buffer_type(o, rw.body, arg)?
                } else {
                    inputs[k].clone()
                };
                if rw.body[buffer].ty != want {
                    buffer = cast_or_realloc(rw, o, buffer, &want).ok_or_else(|| Error("cannot cast".into()))?;
                }
                new.push(buffer);
            }
            let c = rw.remake(op, &new, &types);
            let nr = rw.body[c].results.to_vec();
            replace_with_buffers(rw, op, &nr);
            Ok(())
        }
    }
}

//! PDLToPDLInterp.cpp: `convert-pdl-to-pdl-interp`, the `pdl.pattern`s of a module lowered to one
//! `pdl_interp.func @matcher` that matches them all and a `module @rewriters` of their rewriters

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{builtin, pdl, pdl_interp, Attribute, BlockId, Error, FunctionType, Op, Trait, Type};

use super::predicate::{Pos, PosId, Qual};
use super::predicate::Preds;
use super::tree::{is_range, matcher_tree, rewriter_of, Builder, Node, NodeKind};
use crate::{Body, OpId, RegionId, ValueId};

fn pdl_ty(s: &str) -> Type<'static> {
    Type::try_from(s).expect("a pdl type").owned()
}

fn str_of(a: &Attribute<'_>) -> String {
    if let Attribute::Str { lit, .. } = a { String::from(&**lit) } else { String::new() }
}

fn strs(xs: &[String]) -> Attribute<'static> {
    Attribute::Array(xs.iter().map(|s| Attribute::str(s)).collect())
}

fn i32_attr(v: u32) -> Attribute<'static> {
    Attribute::integer(v.into(), Type::int(32))
}

/// The element of a `!pdl.range<..>`
fn element_of<'a>(t: &Type<'a>) -> Type<'a> {
    match t {
        Type::Extended(e) if e.name == "pdl.range" => pdl_ty(&format!("!pdl.{}", e.inner().unwrap_or("value"))),
        t => t.clone(),
    }
}

/// `!pdl.type` of a `!pdl.value`, `!pdl.range<type>` of a `!pdl.range<value>`
fn type_of_value(t: &Type<'_>) -> Type<'static> {
    pdl_ty(if is_range(t) { "!pdl.range<type>" } else { "!pdl.type" })
}

struct Lowering<'b, 'a> {
    body: &'b mut Body<'a>,
    preds: Preds<'a>,
    /// The position of each value of the patterns
    inputs: BTreeMap<ValueId, PosId>,
}

/// `PatternLowering`
struct State<'a> {
    rewriter_block: BlockId,
    rewriter_names: Vec<String>,
    unique: u32,
    scopes: Vec<Vec<(PosId, ValueId)>>,
    failure_stack: Vec<BlockId>,
    loc_ops: Vec<ValueId>,
    constraint_ops: BTreeMap<usize, OpId>,
    _p: core::marker::PhantomData<&'a ()>,
}

impl<'a> State<'a> {
    fn lookup(&self, p: PosId) -> Option<ValueId> {
        self.scopes.iter().rev().find_map(|s| s.iter().find(|(x, _)| *x == p).map(|(_, v)| *v))
    }

    fn bind(&mut self, p: PosId, v: ValueId) {
        self.scopes.last_mut().expect("a scope").push((p, v));
    }
}

/// Puts `op` at the end of `block`
fn put<'a, O: Op<'a>>(b: &mut Body<'a>, block: BlockId, op: O) -> OpId {
    let o = b.create_op_for(block, Box::new(op));
    b.insert(o, block, None);
    o
}

fn val<'a, O: Op<'a>>(b: &mut Body<'a>, block: BlockId, op: O) -> ValueId {
    let o = put(b, block, op);
    b[o].results[0]
}

/// A new block of `region` before `before`
fn block_before(b: &mut Body<'_>, region: RegionId, before: BlockId) -> BlockId {
    let new = b.add_block(region, &[]);
    b[region].blocks.pop();
    let at = b[region].blocks.iter().position(|x| *x == before).expect("block in region");
    b.region_insert(region, at, new);
    new
}

/// Moves the ops of `from` to the end of `to` and drops `from`
fn merge_into(b: &mut Body<'_>, from: BlockId, to: BlockId) {
    b.splice(from, None, to, None);
    b.remove_block(from);
}

impl<'a> Lowering<'_, 'a> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.body[v].ty.clone()
    }

    /// `generateMatcher`
    fn matcher(&mut self, st: &mut State<'a>, node: &Node, region: RegionId, block: Option<BlockId>) -> BlockId {
        let block = block.unwrap_or_else(|| self.body.add_block(region, &[]));
        st.scopes.push(Vec::new());
        if let NodeKind::Exit = node.kind {
            put(self.body, block, pdl_interp::FinalizeOp::default());
            st.scopes.pop();
            return block;
        }
        let failure = match &node.failure {
            Some(f) => {
                let fb = self.matcher(st, f, region, None);
                st.failure_stack.push(fb);
                fb
            }
            None => *st.failure_stack.last().expect("expected valid failure block"),
        };
        let mut current = block;
        let v = node.pos.map(|p| self.value_at(st, &mut current, p));
        let op_value = v.filter(|v| self.body[*v].ty == pdl_ty("!pdl.operation"));
        if let Some(v) = op_value
            && !st.loc_ops.contains(&v)
        {
            st.loc_ops.push(v);
        }
        match &node.kind {
            NodeKind::Bool { answer, success } => self.bool_node(st, node, *answer, success.as_deref(), &mut current, v.expect("a value")),
            NodeKind::Switch { children } => self.switch_node(st, node, children, current, v.expect("a value")),
            NodeKind::Success { pattern, root } => self.success_node(st, *pattern, *root, &mut current),
            NodeKind::Exit => {}
        }
        while *st.failure_stack.last().expect("unable to locate failure block") != failure {
            st.failure_stack.pop();
        }
        if node.failure.is_some() {
            st.failure_stack.pop();
        }
        if let Some(v) = op_value {
            st.loc_ops.retain(|x| *x != v);
        }
        st.scopes.pop();
        block
    }

    /// `getValueAt`
    fn value_at(&mut self, st: &mut State<'a>, current: &mut BlockId, pos: PosId) -> ValueId {
        if let Some(v) = st.lookup(pos) {
            return v;
        }
        let p = self.preds.pos[pos].clone();
        let parent = p.parent().map(|q| self.value_at(st, current, q));
        let blk = *current;
        let b = &mut *self.body;
        let value = match p {
            Pos::Operation { .. } => {
                let parent = parent.expect("a parent");
                if self.preds.is_operand_defining_op(pos) {
                    let vt = b[parent].ty.clone();
                    val(b, blk, pdl_interp::GetDefiningOpOp { value: parent, value_ty: vt, input_op: pdl_ty("!pdl.operation"), ..Default::default() })
                } else {
                    parent
                }
            }
            Pos::Users { representative, .. } => {
                let mut v = parent.expect("a parent");
                let t = b[v].ty.clone();
                if is_range(&t) && representative {
                    v = val(b, blk, pdl_interp::ExtractOp { range: v, index: i32_attr(0), range_ty: t.clone(), result: element_of(&t), ..Default::default() });
                }
                let vt = b[v].ty.clone();
                val(b, blk, pdl_interp::GetUsersOp { value: v, value_ty: vt, operations: pdl_ty("!pdl.range<operation>"), ..Default::default() })
            }
            Pos::ForEach { .. } => {
                let range = parent.expect("a parent");
                let rt = b[range].ty.clone();
                let region = b.new_region_for(blk);
                let failure = *st.failure_stack.last().expect("expected valid failure block");
                let fe = put(b, blk, pdl_interp::ForEachOp { values: range, region, successor: failure, values_ty: rt.clone(), ..Default::default() });
                let _ = fe;
                let entry = b.add_block(region, &[(element_of(&rt), None)]);
                let cont = b.add_block(region, &[]);
                put(b, cont, pdl_interp::ContinueOp::default());
                st.failure_stack.push(cont);
                *current = entry;
                b[entry].args[0]
            }
            Pos::Operand { index, .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                val(b, blk, pdl_interp::GetOperandOp { input_op: parent, index: i32_attr(index), input_op_ty: t, value: pdl_ty("!pdl.value"), ..Default::default() })
            }
            Pos::OperandGroup { group, variadic, .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                let ty = pdl_ty(if variadic { "!pdl.range<value>" } else { "!pdl.value" });
                val(b, blk, pdl_interp::GetOperandsOp { input_op: parent, index: group.map(i32_attr), input_op_ty: t, value: ty, ..Default::default() })
            }
            Pos::Attribute { ref name, .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                val(b, blk, pdl_interp::GetAttributeOp { input_op: parent, name: Attribute::str(name), input_op_ty: t, attribute: pdl_ty("!pdl.attribute"), ..Default::default() })
            }
            Pos::Type { .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                if t == pdl_ty("!pdl.attribute") {
                    val(b, blk, pdl_interp::GetAttributeTypeOp { value: parent, value_ty: t, result: pdl_ty("!pdl.type"), ..Default::default() })
                } else {
                    let rt = type_of_value(&t);
                    val(b, blk, pdl_interp::GetValueTypeOp { value: parent, value_ty: t, result: rt, ..Default::default() })
                }
            }
            Pos::Result { index, .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                val(b, blk, pdl_interp::GetResultOp { input_op: parent, index: i32_attr(index), input_op_ty: t, value: pdl_ty("!pdl.value"), ..Default::default() })
            }
            Pos::ResultGroup { group, variadic, .. } => {
                let parent = parent.expect("a parent");
                let t = b[parent].ty.clone();
                let ty = pdl_ty(if variadic { "!pdl.range<value>" } else { "!pdl.value" });
                val(b, blk, pdl_interp::GetResultsOp { input_op: parent, index: group.map(i32_attr), input_op_ty: t, value: ty, ..Default::default() })
            }
            Pos::AttributeLiteral(a) => val(b, blk, pdl_interp::CreateAttributeOp { value: a, attribute: pdl_ty("!pdl.attribute"), ..Default::default() }),
            Pos::TypeLiteral(a) => match a {
                Attribute::Type(_) => val(b, blk, pdl_interp::CreateTypeOp { value: a, result: pdl_ty("!pdl.type"), ..Default::default() }),
                a => val(b, blk, pdl_interp::CreateTypesOp { value: a, result: pdl_ty("!pdl.range<type>"), ..Default::default() }),
            },
            Pos::ConstraintResult { question, index } => {
                let o = st.constraint_ops[&question];
                b[o].results[index as usize]
            }
        };
        st.bind(pos, value);
        value
    }

    /// `generate(BoolNode *)`
    fn bool_node(&mut self, st: &mut State<'a>, node: &Node, answer: usize, success_node: Option<&Node>, current: &mut BlockId, v: ValueId) {
        let question = node.question.expect("a question");
        let q = self.preds.quals[question].clone();
        let region = self.body[*current].parent.expect("a block in a region");
        let mut args = Vec::new();
        match &q {
            Qual::EqualTo(p) => args.push(self.value_at(st, current, *p)),
            Qual::Constraint { args: ps, .. } => {
                for p in ps {
                    args.push(self.value_at(st, current, *p));
                }
            }
            _ => {}
        }
        let success = self.body.add_block(region, &[]);
        let failure = *st.failure_stack.last().expect("a failure block");
        let a = self.preds.quals[answer].clone();
        let blk = *current;
        let vt = self.ty(v);
        let b = &mut *self.body;
        match q {
            Qual::IsNotNull => {
                put(b, blk, pdl_interp::IsNotNullOp { value: v, true_dest: success, false_dest: failure, value_ty: vt, ..Default::default() });
            }
            Qual::OperationName => {
                let Qual::OperationNameAnswer(n) = a else { unreachable!() };
                put(b, blk, pdl_interp::CheckOperationNameOp { input_op: v, name: Attribute::str(&n), true_dest: success, false_dest: failure, input_op_ty: vt, ..Default::default() });
            }
            Qual::Type => {
                let Qual::TypeAnswer(t) = a else { unreachable!() };
                if is_range(&vt) {
                    put(b, blk, pdl_interp::CheckTypesOp { value: v, types: t, true_dest: success, false_dest: failure, value_ty: vt, ..Default::default() });
                } else {
                    put(b, blk, pdl_interp::CheckTypeOp { value: v, type_: t, true_dest: success, false_dest: failure, value_ty: vt, ..Default::default() });
                }
            }
            Qual::Attribute => {
                let Qual::AttributeAnswer(c) = a else { unreachable!() };
                put(b, blk, pdl_interp::CheckAttributeOp { attribute: v, constant_value: c, true_dest: success, false_dest: failure, attribute_ty: vt, ..Default::default() });
            }
            Qual::OperandCountAtLeast | Qual::OperandCount => {
                let Qual::Unsigned(n) = a else { unreachable!() };
                let at_least = matches!(q, Qual::OperandCountAtLeast);
                put(b, blk, pdl_interp::CheckOperandCountOp { input_op: v, count: i32_attr(n), compare_at_least: at_least, true_dest: success, false_dest: failure, input_op_ty: vt, ..Default::default() });
            }
            Qual::ResultCountAtLeast | Qual::ResultCount => {
                let Qual::Unsigned(n) = a else { unreachable!() };
                let at_least = matches!(q, Qual::ResultCountAtLeast);
                put(b, blk, pdl_interp::CheckResultCountOp { input_op: v, count: i32_attr(n), compare_at_least: at_least, true_dest: success, false_dest: failure, input_op_ty: vt, ..Default::default() });
            }
            Qual::EqualTo(_) => {
                let t = matches!(a, Qual::True);
                let (td, fd) = if t { (success, failure) } else { (failure, success) };
                put(b, blk, pdl_interp::AreEqualOp { lhs: v, rhs: args[0], true_dest: td, false_dest: fd, lhs_ty: vt, ..Default::default() });
            }
            Qual::Constraint { name, results, negated, .. } => {
                let args_ty: Vec<Type<'a>> = args.iter().map(|x| b[*x].ty.clone()).collect();
                let o = put(
                    b,
                    blk,
                    pdl_interp::ApplyConstraintOp { args, name: Attribute::str(&name), is_negated: negated.then_some(Attribute::Bool(true)), true_dest: success, false_dest: failure, args_ty, results, ..Default::default() },
                );
                st.constraint_ops.insert(question, o);
            }
            _ => unreachable!("generating unknown predicate operation"),
        }
        self.matcher(st, success_node.expect("a success node"), region, Some(success));
    }

    /// `generate(SwitchNode *)`
    fn switch_node(&mut self, st: &mut State<'a>, node: &Node, children: &[(usize, Option<Box<Node>>)], current: BlockId, v: ValueId) {
        let question = node.question.expect("a question");
        let q = self.preds.quals[question].clone();
        let region = self.body[current].parent.expect("a block in a region");
        let default_dest = *st.failure_stack.last().expect("a failure block");
        let vt = self.ty(v);
        let unsigned = |l: &Lowering<'_, 'a>, a: usize| if let Qual::Unsigned(n) = l.preds.quals[a] { n } else { 0 };
        if matches!(q, Qual::OperandCountAtLeast | Qual::ResultCountAtLeast) {
            let mut sorted: Vec<usize> = (0..children.len()).collect();
            sorted.sort_by(|l, r| unsigned(self, children[*r].0).cmp(&unsigned(self, children[*l].0)));
            st.failure_stack.push(default_dest);
            for i in sorted {
                let (a, c) = &children[i];
                let child_block = self.matcher(st, c.as_deref().expect("a child"), region, None);
                let pred_block = block_before(self.body, region, child_block);
                let n = unsigned(self, *a);
                if matches!(q, Qual::OperandCountAtLeast) {
                    put(self.body, pred_block, pdl_interp::CheckOperandCountOp { input_op: v, count: i32_attr(n), compare_at_least: true, true_dest: child_block, false_dest: default_dest, input_op_ty: vt.clone(), ..Default::default() });
                } else {
                    put(self.body, pred_block, pdl_interp::CheckResultCountOp { input_op: v, count: i32_attr(n), compare_at_least: true, true_dest: child_block, false_dest: default_dest, input_op_ty: vt.clone(), ..Default::default() });
                }
                *st.failure_stack.last_mut().expect("a failure block") = pred_block;
            }
            let first = st.failure_stack.pop().expect("a failure block");
            merge_into(self.body, first, current);
            return;
        }
        let mut dests: Vec<(usize, BlockId)> = Vec::new();
        for (a, c) in children {
            let blk = self.matcher(st, c.as_deref().expect("a child"), region, None);
            dests.push((*a, blk));
        }
        let cases: Vec<BlockId> = dests.iter().map(|(_, b)| *b).collect();
        let answers: Vec<Qual<'a>> = dests.iter().map(|(a, _)| self.preds.quals[*a].clone()).collect();
        let b = &mut *self.body;
        match q {
            Qual::OperandCount | Qual::ResultCount => {
                let ns: Vec<String> = answers.iter().map(|a| if let Qual::Unsigned(n) = a { format!("{n}") } else { String::new() }).collect();
                let case_values = Attribute::Builtin { name: "dense".into(), body: format!("<[{}]>", ns.join(", ")).into(), ty: Some(Type::vector(&[ns.len() as i64], &[false], Type::int(32))) };
                if matches!(q, Qual::OperandCount) {
                    put(b, current, pdl_interp::SwitchOperandCountOp { input_op: v, case_values, default_dest, cases, input_op_ty: vt, ..Default::default() });
                } else {
                    put(b, current, pdl_interp::SwitchResultCountOp { input_op: v, case_values, default_dest, cases, input_op_ty: vt, ..Default::default() });
                }
            }
            Qual::OperationName => {
                let ns: Vec<String> = answers.iter().map(|a| if let Qual::OperationNameAnswer(n) = a { n.clone() } else { String::new() }).collect();
                put(b, current, pdl_interp::SwitchOperationNameOp { input_op: v, case_values: strs(&ns), default_dest, cases, input_op_ty: vt, ..Default::default() });
            }
            Qual::Type => {
                let ts: Vec<Attribute<'a>> = answers.into_iter().map(|a| if let Qual::TypeAnswer(t) = a { t } else { Attribute::Unit }).collect();
                if is_range(&vt) {
                    put(b, current, pdl_interp::SwitchTypesOp { value: v, case_values: Attribute::Array(ts), default_dest, cases, value_ty: vt, ..Default::default() });
                } else {
                    put(b, current, pdl_interp::SwitchTypeOp { value: v, case_values: Attribute::Array(ts), default_dest, cases, value_ty: vt, ..Default::default() });
                }
            }
            Qual::Attribute => {
                let xs: Vec<Attribute<'a>> = answers.into_iter().map(|a| if let Qual::AttributeAnswer(t) = a { t } else { Attribute::Unit }).collect();
                put(b, current, pdl_interp::SwitchAttributeOp { attribute: v, case_values: Attribute::Array(xs), default_dest, cases, attribute_ty: vt, ..Default::default() });
            }
            _ => unreachable!("generating unknown switch predicate"),
        }
    }

    /// `generate(SuccessNode *)`
    fn success_node(&mut self, st: &mut State<'a>, pattern: OpId, root: ValueId, current: &mut BlockId) {
        let mut used: Vec<PosId> = Vec::new();
        let rewriter = self.rewriter(st, pattern, &mut used);
        let mut mapped = Vec::new();
        for p in used {
            mapped.push(self.value_at(st, current, p));
        }
        let src = &*self.body;
        let generated: Vec<String> = rewriter_of(src, pattern)
            .and_then(|r| src[r].typed::<pdl::RewriteOp>().map(|r| r.body_region))
            .and_then(|r| src[r].blocks.first().copied())
            .map(|blk| src.block_ops(blk).into_iter().filter_map(|o| src[o].typed::<pdl::OperationOp>().and_then(|op| op.op_name.as_ref().map(str_of))).collect())
            .unwrap_or_default();
        let root_kind = src.def_op(root).and_then(|o| src[o].typed::<pdl::OperationOp>()).and_then(|o| o.op_name.as_ref().map(|n| Attribute::str(&str_of(n))));
        let benefit = src[pattern].typed::<pdl::PatternOp>().map(|p| p.benefit.clone()).unwrap_or_default();
        let inputs_ty: Vec<Type<'a>> = mapped.iter().map(|v| src[*v].ty.clone()).collect();
        let op = pdl_interp::RecordMatchOp {
            inputs: mapped,
            matched_ops: st.loc_ops.clone(),
            rewriter,
            root_kind,
            generated_ops: (!generated.is_empty()).then(|| strs(&generated)),
            benefit,
            dest: *st.failure_stack.last().expect("a failure block"),
            inputs_ty,
            matched_ops_ty: pdl_ty("!pdl.operation"),
            ..Default::default()
        };
        put(self.body, *current, op);
    }

    /// `generateRewriter`: the rewriter function of `pattern`, its arguments' positions in `used`
    fn rewriter(&mut self, st: &mut State<'a>, pattern: OpId, used: &mut Vec<PosId>) -> Attribute<'a> {
        let mut name = self.body[pattern].typed::<pdl::PatternOp>().and_then(|p| p.sym_name.as_ref().map(str_of)).unwrap_or_else(|| String::from("pdl_generated_rewriter"));
        // SymbolTable::insert
        if st.rewriter_names.contains(&name) {
            loop {
                let candidate = format!("{name}_{}", st.unique);
                st.unique += 1;
                if !st.rewriter_names.contains(&candidate) {
                    name = candidate;
                    break;
                }
            }
        }
        st.rewriter_names.push(name.clone());
        let region = self.body.new_region_for(st.rewriter_block);
        let func_ty = Attribute::Type(Type::Function(Box::new(FunctionType { inputs: Vec::new(), results: Vec::new() })));
        let func = put(self.body, st.rewriter_block, pdl_interp::FuncOp { sym_name: Attribute::str(&name), function_type: func_ty, body: region, ..Default::default() });
        let entry = self.body.add_block(region, &[]);
        let mut rw = Rewrite { entry, values: BTreeMap::new(), used };
        let rewrite_op = rewriter_of(self.body, pattern).expect("a pdl.rewrite");
        let r = self.body[rewrite_op].typed::<pdl::RewriteOp>().expect("a pdl.rewrite").clone();
        if let Some(n) = &r.name {
            let mut args = Vec::new();
            if let Some(root) = r.root.first() {
                args.push(self.map_value(&mut rw, *root));
            }
            for a in &r.external_args {
                args.push(self.map_value(&mut rw, *a));
            }
            let args_ty = self.types(&args);
            put(self.body, entry, pdl_interp::ApplyRewriteOp { args, name: n.clone(), args_ty, results: Vec::new(), ..Default::default() });
        } else if let Some(&blk) = self.body[r.body_region].blocks.first() {
            for o in self.body.block_ops(blk) {
                self.rewrite_op(&mut rw, o);
            }
        }
        let inputs: Vec<Type<'a>> = self.body[entry].args.iter().map(|a| self.body[*a].ty.clone()).collect();
        self.body.update::<pdl_interp::FuncOp>(func, |f| f.function_type = Attribute::Type(Type::Function(Box::new(FunctionType { inputs, results: Vec::new() }))));
        put(self.body, entry, pdl_interp::FinalizeOp::default());
        Attribute::SymbolRef(vec!["rewriters".into(), name.into()])
    }

    /// `mapRewriteValue`
    fn map_value(&mut self, rw: &mut Rewrite<'_>, old: ValueId) -> ValueId {
        if let Some(v) = rw.values.get(&old) {
            return *v;
        }
        let d = self.body.def_op(old).expect("a pdl value is an op's result");
        let ty = self.body[old].ty.clone();
        let made: Option<Box<dyn Op<'a> + 'a>> = if let Some(a) = self.body[d].typed::<pdl::AttributeOp>() {
            a.value.clone().map(|value| Box::new(pdl_interp::CreateAttributeOp { value, attribute: pdl_ty("!pdl.attribute"), ..Default::default() }) as Box<dyn Op<'a> + 'a>)
        } else if let Some(t) = self.body[d].typed::<pdl::TypeOp>() {
            t.constant_type.clone().map(|value| Box::new(pdl_interp::CreateTypeOp { value, result: pdl_ty("!pdl.type"), ..Default::default() }) as Box<dyn Op<'a> + 'a>)
        } else if let Some(t) = self.body[d].typed::<pdl::TypesOp>() {
            t.constant_types.clone().map(|value| Box::new(pdl_interp::CreateTypesOp { value, result: ty.clone(), ..Default::default() }) as Box<dyn Op<'a> + 'a>)
        } else {
            None
        };
        let v = match made {
            Some(op) => {
                let o = self.body.create_op_for(rw.entry, op);
                self.body.insert(o, rw.entry, None);
                self.body[o].results[0]
            }
            None => {
                let pos = *self.inputs.get(&old).expect("expected value to be a pattern input");
                rw.used.push(pos);
                self.body.add_arg(rw.entry, ty)
            }
        };
        rw.values.insert(old, v);
        v
    }

    fn map_all(&mut self, rw: &mut Rewrite<'_>, vs: &[ValueId]) -> Vec<ValueId> {
        vs.iter().map(|v| self.map_value(rw, *v)).collect()
    }

    fn types(&self, vs: &[ValueId]) -> Vec<Type<'a>> {
        vs.iter().map(|v| self.ty(*v)).collect()
    }

    /// `generateRewriter` of one op of the rewrite region
    fn rewrite_op(&mut self, rw: &mut Rewrite<'_>, o: OpId) {
        let node = self.body[o].op.clone_box();
        let results = self.body[o].results.to_vec();
        let result_ty = results.first().map(|r| self.body[*r].ty.clone()).unwrap_or_default();
        let entry = rw.entry;
        let n = &*node;
        if let Some(r) = mlirformat::downcast_ref::<pdl::ApplyNativeRewriteOp<'a>>(n) {
            let args = self.map_all(rw, &r.args);
            let args_ty = self.types(&args);
            let op = put(self.body, entry, pdl_interp::ApplyRewriteOp { args, name: r.name.clone(), args_ty, results: r.results.clone(), ..Default::default() });
            for (a, b) in results.iter().zip(self.body[op].results.to_vec()) {
                rw.values.insert(*a, b);
            }
        } else if let Some(a) = mlirformat::downcast_ref::<pdl::AttributeOp<'a>>(n) {
            let v = val(self.body, entry, pdl_interp::CreateAttributeOp { value: a.value.clone().unwrap_or_default(), attribute: pdl_ty("!pdl.attribute"), ..Default::default() });
            rw.values.insert(results[0], v);
        } else if let Some(e) = mlirformat::downcast_ref::<pdl::EraseOp<'a>>(n) {
            let v = self.map_value(rw, e.op_value);
            put(self.body, entry, pdl_interp::EraseOp { input_op: v, input_op_ty: pdl_ty("!pdl.operation"), ..Default::default() });
        } else if let Some(op) = mlirformat::downcast_ref::<pdl::OperationOp<'a>>(n) {
            self.rewrite_operation(rw, o, op.clone());
        } else if let Some(r) = mlirformat::downcast_ref::<pdl::RangeOp<'a>>(n) {
            let args = self.map_all(rw, &r.arguments);
            let arguments_ty = self.types(&args);
            let v = val(self.body, entry, pdl_interp::CreateRangeOp { arguments: args, arguments_ty, result: result_ty, ..Default::default() });
            rw.values.insert(results[0], v);
        } else if let Some(r) = mlirformat::downcast_ref::<pdl::ReplaceOp<'a>>(n) {
            let mut repl = Vec::new();
            if let Some(&op) = r.repl_operation.first() {
                let no_results = self.body.def_op(r.op_value).and_then(|d| self.body[d].typed::<pdl::OperationOp>()).is_some_and(|o| o.type_values.is_empty());
                if !no_results {
                    let m = self.map_value(rw, op);
                    repl.push(val(self.body, entry, pdl_interp::GetResultsOp { input_op: m, input_op_ty: pdl_ty("!pdl.operation"), value: pdl_ty("!pdl.range<value>"), ..Default::default() }));
                }
            } else {
                repl = self.map_all(rw, &r.repl_values);
            }
            let target = self.map_value(rw, r.op_value);
            if repl.is_empty() {
                put(self.body, entry, pdl_interp::EraseOp { input_op: target, input_op_ty: pdl_ty("!pdl.operation"), ..Default::default() });
            } else {
                let repl_values_ty = self.types(&repl);
                put(self.body, entry, pdl_interp::ReplaceOp { input_op: target, repl_values: repl, input_op_ty: pdl_ty("!pdl.operation"), repl_values_ty, ..Default::default() });
            }
        } else if let Some(r) = mlirformat::downcast_ref::<pdl::ResultOp<'a>>(n) {
            let p = self.map_value(rw, r.parent);
            let v = val(self.body, entry, pdl_interp::GetResultOp { input_op: p, index: r.index.clone(), input_op_ty: pdl_ty("!pdl.operation"), value: pdl_ty("!pdl.value"), ..Default::default() });
            rw.values.insert(results[0], v);
        } else if let Some(r) = mlirformat::downcast_ref::<pdl::ResultsOp<'a>>(n) {
            let p = self.map_value(rw, r.parent);
            let v = val(self.body, entry, pdl_interp::GetResultsOp { input_op: p, index: r.index.clone(), input_op_ty: pdl_ty("!pdl.operation"), value: result_ty, ..Default::default() });
            rw.values.insert(results[0], v);
        } else if let Some(t) = mlirformat::downcast_ref::<pdl::TypeOp<'a>>(n) {
            if let Some(value) = t.constant_type.clone() {
                let v = val(self.body, entry, pdl_interp::CreateTypeOp { value, result: pdl_ty("!pdl.type"), ..Default::default() });
                rw.values.insert(results[0], v);
            }
        } else if let Some(t) = mlirformat::downcast_ref::<pdl::TypesOp<'a>>(n) {
            if let Some(value) = t.constant_types.clone() {
                let v = val(self.body, entry, pdl_interp::CreateTypesOp { value, result: result_ty, ..Default::default() });
                rw.values.insert(results[0], v);
            }
        }
    }

    /// `generateRewriter(pdl::OperationOp)`
    fn rewrite_operation(&mut self, rw: &mut Rewrite<'_>, o: OpId, op: pdl::OperationOp<'a>) {
        let entry = rw.entry;
        let operands = self.map_all(rw, &op.operand_values);
        let attributes = self.map_all(rw, &op.attribute_values);
        let mut inferred = false;
        let types = self.result_types(rw, o, &op, &mut inferred);
        let name = op.op_name.clone().unwrap_or_default();
        let (operands_ty, types_ty) = (self.types(&operands), self.types(&types));
        let created = val(
            &mut self.body,
            entry,
            pdl_interp::CreateOperationOp {
                input_operands: operands,
                input_attributes: attributes,
                input_result_types: types,
                name,
                input_attribute_names: op.attribute_value_names.clone(),
                inferred_result_types: inferred,
                input_operands_ty: operands_ty,
                input_attributes_ty: pdl_ty("!pdl.attribute"),
                input_result_types_ty: types_ty,
                result_op: pdl_ty("!pdl.operation"),
                ..Default::default()
            },
        );
        let res = self.body[o].results[0];
        rw.values.insert(res, created);
        let result_tys = &op.type_values;
        if result_tys.len() == 1 && is_range(&self.body[result_tys[0]].ty) {
            if !rw.values.contains_key(&result_tys[0]) {
                let results = val(self.body, entry, pdl_interp::GetResultsOp { input_op: created, input_op_ty: pdl_ty("!pdl.operation"), value: pdl_ty("!pdl.range<value>"), ..Default::default() });
                let t = val(self.body, entry, pdl_interp::GetValueTypeOp { value: results, value_ty: pdl_ty("!pdl.range<value>"), result: pdl_ty("!pdl.range<type>"), ..Default::default() });
                rw.values.insert(result_tys[0], t);
            }
            return;
        }
        let mut variable = false;
        for (i, t) in result_tys.iter().enumerate() {
            if rw.values.contains_key(t) {
                continue;
            }
            let variadic = is_range(&self.body[*t].ty);
            variable |= variadic;
            let vt = pdl_ty(if variadic { "!pdl.range<value>" } else { "!pdl.value" });
            let result = if variable {
                val(self.body, entry, pdl_interp::GetResultsOp { input_op: created, index: Some(i32_attr(i as u32)), input_op_ty: pdl_ty("!pdl.operation"), value: vt.clone(), ..Default::default() })
            } else {
                val(self.body, entry, pdl_interp::GetResultOp { input_op: created, index: i32_attr(i as u32), input_op_ty: pdl_ty("!pdl.operation"), value: vt.clone(), ..Default::default() })
            };
            let ty = val(self.body, entry, pdl_interp::GetValueTypeOp { value: result, value_ty: vt.clone(), result: type_of_value(&vt), ..Default::default() });
            rw.values.insert(*t, ty);
        }
    }

    /// `generateOperationResultTypeRewriter`
    fn result_types(&mut self, rw: &mut Rewrite<'_>, o: OpId, op: &pdl::OperationOp<'a>, inferred: &mut bool) -> Vec<ValueId> {
        let block = self.body[o].parent;
        let mut types = Vec::new();
        let mut resolved = true;
        for t in &op.type_values {
            if let Some(v) = rw.values.get(t) {
                types.push(*v);
                continue;
            }
            if self.body.def_op(*t).and_then(|d| self.body[d].parent) != block {
                types.push(self.map_value(rw, *t));
                continue;
            }
            types.clear();
            resolved = false;
            break;
        }
        if !op.type_values.is_empty() && resolved {
            return types;
        }
        // hasTypeInference
        let infers = op.op_name.as_ref().map(str_of).and_then(|n| self.body.ctx.opt.op_info(&n)).is_some_and(|i| i.has(Trait::InferTypeOpInterface));
        if infers {
            *inferred = true;
            return Vec::new();
        }
        let result = self.body[o].results[0];
        for u in self.body[result].uses.to_vec() {
            let Some(r) = self.body[u.op].typed::<pdl::ReplaceOp>() else { continue };
            if u.index == 0 {
                continue;
            }
            let repl_val = r.op_value;
            let Some(replaced) = self.body.def_op(repl_val) else { continue };
            if self.body[replaced].parent == block && !self.body.is_before(replaced, o) {
                continue;
            }
            let m = self.map_value(rw, repl_val);
            let results = val(self.body, rw.entry, pdl_interp::GetResultsOp { input_op: m, input_op_ty: pdl_ty("!pdl.operation"), value: pdl_ty("!pdl.range<value>"), ..Default::default() });
            let t = val(self.body, rw.entry, pdl_interp::GetValueTypeOp { value: results, value_ty: pdl_ty("!pdl.range<value>"), result: pdl_ty("!pdl.range<type>"), ..Default::default() });
            return vec![t];
        }
        Vec::new()
    }
}

/// The state of one rewriter function: its entry block, the values made for the pattern's, and
/// the positions of the matched values it takes
struct Rewrite<'u> {
    entry: BlockId,
    values: BTreeMap<ValueId, ValueId>,
    used: &'u mut Vec<PosId>,
}

/// `PDLToPDLInterpPass`
#[crate::pass("convert-pdl-to-pdl-interp", on = "builtin.module")]
pub fn convert_pdl_to_pdl_interp<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let top = body.top_block(op);
    let patterns: Vec<OpId> = body.block_ops(top).into_iter().filter(|o| body[*o].is::<pdl::PatternOp>()).collect();
    let mut tree = Builder { body: &*body, preds: Preds::default(), inputs: BTreeMap::new() };
    // the root position is the matcher's argument
    tree.preds.root();
    let root = matcher_tree(&mut tree, &patterns);
    let Builder { preds, inputs, .. } = tree;
    // the matcher function and the rewriter module, at the start of the module
    let first = body.block_ops(top).first().copied();
    let matcher_region = body.new_region_for(top);
    let op_ty = pdl_ty("!pdl.operation");
    let func_ty = Attribute::Type(Type::Function(Box::new(FunctionType { inputs: vec![op_ty.clone()], results: Vec::new() })));
    let matcher = body.create_op_for(top, Box::new(pdl_interp::FuncOp { sym_name: Attribute::str("matcher"), function_type: func_ty, body: matcher_region, ..Default::default() }));
    let rewriters_region = body.new_region_for(top);
    let rewriters = body.create_op_for(top, Box::new(builtin::ModuleOp { sym_name: Some(String::from("rewriters")), body: rewriters_region, ..Default::default() }));
    match first {
        Some(f) => {
            body.insert_before(matcher, f);
            body.insert_before(rewriters, f);
        }
        None => {
            body.insert(matcher, top, None);
            body.insert(rewriters, top, None);
        }
    }
    let entry = body.add_block(matcher_region, &[(op_ty, None)]);
    let rewriter_block = body.add_block(rewriters_region, &[]);
    let arg = body[entry].args[0];
    let mut st = State {
        rewriter_block,
        rewriter_names: Vec::new(),
        unique: 0,
        scopes: vec![Vec::new()],
        failure_stack: Vec::new(),
        loc_ops: Vec::new(),
        constraint_ops: BTreeMap::new(),
        _p: core::marker::PhantomData,
    };
    let mut l = Lowering { body, preds, inputs };
    let root_pos = l.preds.root();
    st.bind(root_pos, arg);
    let first_block = l.matcher(&mut st, &root, matcher_region, None);
    merge_into(l.body, first_block, entry);
    for p in patterns {
        l.body.erase(p);
    }
    Ok(())
}

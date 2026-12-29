//! `ScalarizeSingleElementTensorReturn`：私有函数返回只有一个元素的静态张量时，改成直接返回那个元素
//! （MLIR 的 `-scalarize-single-element-tensor-return`，`ScalarizeFunctionResult.cpp`）。
//!
//! - 候选：模块顶层有函数体的私有 `func.func`，恰一个返回值，是静态形状、一个元素的有秩张量；
//! - 函数的使用者都得是直接的 `func.call`；调用者是公开函数时不改；调用者本身也是候选时，它得先能改才行；
//! - 返回处取出元素（`tensor.extract`，能折就折），调用处新建返回标量的调用，结果还有人用时用 `tensor.from_elements` 包回张量。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, OpId, Ty, ValueId};
use mlirformat::{ApInt, Const};
use mlirformat::dialects::{arith, func, tensor};
use mlircontext::{At, StaticSingleAssignment};
use mlirformat::SymbolVisibility;

use crate::behaviors::Folded;
use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 单元素张量返回值改成标量
pub struct ScalarizeSingleElementTensorReturn {
    behaviors: Behaviors,
}

impl Default for ScalarizeSingleElementTensorReturn {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Pass for ScalarizeSingleElementTensorReturn {
    fn name(&self) -> &str {
        "scalarize-single-element-tensor-return"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let mut a = Analysis::new(ssa, op);
        let funcs = a.funcs.clone();
        for &f in &funcs {
            if a.candidates.contains_key(&f) {
                a.state(ssa, f);
            }
        }
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        for f in a.order.iter().rev() {
            let (ty, returns) = a.candidates[f].clone();
            let calls = a.calls.get(f).cloned().unwrap_or_default();
            rewrite(&mut rw, &self.behaviors, *f, &ty, &returns, &calls);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Visiting,
    Blocked,
    Rewritable,
}

struct Analysis {
    module: OpId,
    /// 模块顶层的函数
    funcs: Vec<OpId>,
    /// 候选：（张量类型, 各 `func.return`）
    candidates: BTreeMap<OpId, (Ty, Vec<OpId>)>,
    calls: BTreeMap<OpId, Vec<OpId>>,
    states: BTreeMap<OpId, State>,
    /// 先能改的在前
    order: Vec<OpId>,
}

fn is_public(f: &func::FuncOp) -> bool {
    SymbolVisibility::from_word(f.sym_visibility.as_deref()) == SymbolVisibility::Public
}

impl Analysis {
    fn new(ssa: &StaticSingleAssignment<'_>, module: OpId) -> Self {
        let mut funcs = Vec::new();
        for &r in ssa.op(module).regions() {
            for &b in ssa.region(r).blocks() {
                funcs.extend(ssa.block(b).ops().filter(|&o| ssa.op(o).is::<func::FuncOp>()));
            }
        }
        let mut candidates = BTreeMap::new();
        for &f in &funcs {
            if let Some(c) = candidate(ssa, f) {
                candidates.insert(f, c);
            }
        }
        Self { module, funcs, candidates, calls: BTreeMap::new(), states: BTreeMap::new(), order: Vec::new() }
    }

    /// 引用符号 `name` 的 op（上游 `SymbolUserMap::getUsers`）
    fn users(&self, ssa: &StaticSingleAssignment<'_>, name: &str) -> Vec<OpId> {
        let refers = |a: Attr| matches!(a, AttrData::SymbolRef(p) if p.len() == 1 && &*p[0] == name);
        ssa.op(self.module)
            .preorder()
            .into_iter()
            .filter(|&o| o != self.module)
            .filter(|&o| {
                let d = ssa.op(o).data();
                d.attr_list(ssa.cfg().interners()).chain(d.prop_list(ssa.cfg().interners())).any(|(_, v)| refers(v))
            })
            .collect()
    }

    fn state(&mut self, ssa: &StaticSingleAssignment<'_>, f: OpId) -> State {
        if let Some(&s) = self.states.get(&f) {
            return if s == State::Visiting { State::Blocked } else { s };
        }
        if !self.candidates.contains_key(&f) {
            self.states.insert(f, State::Blocked);
            return State::Blocked;
        }
        self.states.insert(f, State::Visiting);
        let Some(fo) = ssa.op(f).get::<func::FuncOp>() else { return State::Blocked };
        let mut calls = Vec::new();
        for u in self.users(ssa, &fo.sym_name) {
            if !ssa.op(u).is::<func::Call>() {
                self.states.insert(f, State::Blocked);
                return State::Blocked;
            }
            calls.push(u);
            let Some(caller) = ssa.op(u).ancestors().find(|&p| ssa.op(p).is::<func::FuncOp>()) else { continue };
            if ssa.op(caller).get::<func::FuncOp>().is_some_and(|c| is_public(&c)) {
                self.states.insert(f, State::Blocked);
                return State::Blocked;
            }
            if self.candidates.contains_key(&caller) && self.state(ssa, caller) != State::Rewritable {
                self.states.insert(f, State::Blocked);
                return State::Blocked;
            }
        }
        self.calls.insert(f, calls);
        self.states.insert(f, State::Rewritable);
        self.order.push(f);
        State::Rewritable
    }
}

/// 候选函数的（张量类型, 各 `func.return`）
fn candidate(ssa: &StaticSingleAssignment<'_>, f: OpId) -> Option<(Ty, Vec<OpId>)> {
    let fo = ssa.op(f).get::<func::FuncOp>()?;
    let blocks = ssa.region(fo.body).blocks().to_vec();
    if blocks.is_empty() || is_public(&fo) {
        return None;
    }
    let ft = fo.function_type.function()?;
    let [ty] = &ft.results[..] else { return None };
    let shape = ty.dims()?;
    if !matches!(ty, TypeData::Shaped(s) if s.kind == mlircontext::ShapedKind::Tensor) || shape.iter().any(|&d| d != 1) {
        return None;
    }
    let returns: Vec<OpId> = blocks.iter().filter_map(|&b| ssa.block(b).last_op()).filter(|&o| ssa.op(o).is::<func::Return>()).collect();
    (!returns.is_empty()).then(|| (ty.clone(), returns))
}

/// 建 `tensor.extract` 并试着折叠（上游 `createOrFold`）
fn extract(rw: &mut Rewriter<'_, '_>, behaviors: &Behaviors, tensor: ValueId, indices: Vec<ValueId>, elem: Ty, before: OpId) -> ValueId {
    let result_ty = rw.ssa().cfg().interners().legacy_ty(&elem);
    let e = rw.create(&tensor::ExtractOp { tensor, indices, result: result_ty, ..Default::default() }, before);
    let v = rw.ssa().op(e).result(0);
    let consts: Vec<Option<Attr>> = rw.ssa().op(e).operands().iter().map(|&x| behaviors.fold().constant_attr(rw.ctx(), rw.ssa(), x)).collect();
    let refs: Vec<Option<Attr>> = consts.iter().map(Option::as_ref).collect();
    let Some(folded) = behaviors.fold().fold_with(rw.ctx(), rw.ssa(), e, &refs) else { return v };
    let new = match folded.first() {
        Some(Folded::Value(x)) => *x,
        Some(Folded::Attr(a)) => {
            let Some((name, st)) = behaviors.fold().materialize(rw.ssa(), "tensor", a, result_ty) else { return v };
            let c = rw.create_state(name, st, At::Before(before));
            rw.ssa().op(c).result(0)
        }
        None => return v,
    };
    rw.replace(e, &[new]);
    new
}

fn rewrite(rw: &mut Rewriter<'_, '_>, behaviors: &Behaviors, f: OpId, ty: Ty, returns: &[OpId], calls: &[OpId]) {
    let Some(mut fo) = rw.ssa().op(f).get::<func::FuncOp>() else { return };
    let rank = ty.dims().map_or(0, |d| d.len());
    let elem = ty.element_type().clone();
    let mut indices = Vec::new();
    if rank != 0 {
        let Some(&entry) = rw.ssa().region(fo.body).blocks().first() else { return };
        let value = Attribute::from(Const::int(ApInt::new(64, 0), Ty::INDEX));
        let zero = rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, At::Start(entry));
        let z = rw.ssa().op(zero).result(0);
        indices = vec![z; rank];
    }
    for &r in returns {
        let Some(ret) = rw.ssa().op(r).get::<func::Return>() else { continue };
        let [t] = ret.operands[..] else { continue };
        let s = extract(rw, behaviors, t, indices.clone(), elem.clone(), r);
        rw.update(r, &func::Return { operands: vec![s], ..ret });
    }
    let Some(ft) = fo.function_type.function().cloned() else { return };
    fo.function_type = TypeData::Function(alloc::boxed::Box::new(FunctionType { inputs: ft.inputs.clone(), results: vec![elem.clone()] }));
    rw.update(f, &fo);
    for &c in calls {
        let Some(call) = rw.ssa().op(c).get::<func::Call>() else { continue };
        let results_ty: Vec<Ty> = vec![rw.ssa().cfg().interners().legacy_ty(&elem)];
        let new = rw.create(&func::Call { results: results_ty, ..call }, c);
        let old = rw.ssa().op(c).result(0);
        if rw.ssa().value(old).has_uses() {
            let s = rw.ssa().op(new).result(0);
            let result_ty = rw.ssa().cfg().interners().legacy_ty(&ty);
            let boxed = rw.create_value(&tensor::FromElementsOp { elements: vec![s], result: result_ty, ..Default::default() }, c);
            rw.replace(c, &[boxed]);
        } else {
            rw.erase(c);
        }
    }
}

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use mlirformat::{Error, NamedAttr, Str, Type};

use mlirformat::Op;

use crate::{BlockId, Body, InsertPoint, Listener, OpData, OpId, RegionId, Rewriter, ValueId};
use mlirformat::{builtin, scf_hand};

const PURE: &str = "__pure_type_conversion__";

pub type LegalityFn<'c> = Box<dyn Fn(&Body<'_>, OpId) -> Option<bool> + 'c>;

pub enum Action<'c> {
    Legal,
    Dynamic(LegalityFn<'c>),
    Illegal,
}

#[derive(Default)]
pub struct ConversionTarget<'c> {
    ops: BTreeMap<String, (Action<'c>, bool)>,
    dialects: BTreeMap<String, Action<'c>>,
    unknown: Option<Action<'c>>,
}

impl<'c> ConversionTarget<'c> {
    pub fn op(&mut self, name: &str, action: Action<'c>) -> &mut Self {
        self.ops.insert(name.into(), (action, false));
        self
    }

    pub fn legal_op(&mut self, name: &str) -> &mut Self {
        self.op(name, Action::Legal)
    }

    pub fn illegal_op(&mut self, name: &str) -> &mut Self {
        self.op(name, Action::Illegal)
    }

    pub fn dynamic_op(&mut self, name: &str, f: impl Fn(&Body<'_>, OpId) -> Option<bool> + 'c) -> &mut Self {
        self.op(name, Action::Dynamic(Box::new(f)))
    }

    pub fn recursively_legal(&mut self, name: &str) -> &mut Self {
        if let Some(e) = self.ops.get_mut(name) {
            e.1 = true;
        }
        self
    }

    pub fn dialect(&mut self, ns: &str, action: Action<'c>) -> &mut Self {
        self.dialects.insert(ns.into(), action);
        self
    }

    pub fn legal_dialect(&mut self, ns: &str) -> &mut Self {
        self.dialect(ns, Action::Legal)
    }

    pub fn illegal_dialect(&mut self, ns: &str) -> &mut Self {
        self.dialect(ns, Action::Illegal)
    }

    pub fn unknown(&mut self, action: Action<'c>) -> &mut Self {
        self.unknown = Some(action);
        self
    }

    fn info(&self, name: &str) -> Option<(&Action<'c>, bool)> {
        if let Some((a, r)) = self.ops.get(name) {
            return Some((a, *r));
        }
        let ns = name.split_once('.').map_or(name, |(ns, _)| ns);
        self.dialects.get(ns).or(self.unknown.as_ref()).map(|a| (a, false))
    }

    pub fn action(&self, name: &str) -> Option<&Action<'c>> {
        self.info(name).map(|i| i.0)
    }

    pub fn is_legal(&self, b: &Body<'_>, op: OpId) -> Option<bool> {
        let (action, recursive) = self.info(&b[op].name())?;
        let legal = match action {
            Action::Dynamic(f) => f(b, op).unwrap_or(false),
            Action::Legal => true,
            Action::Illegal => false,
        };
        legal.then_some(recursive)
    }

    pub fn is_illegal(&self, b: &Body<'_>, op: OpId) -> bool {
        match self.info(&b[op].name()) {
            None => false,
            Some((Action::Dynamic(f), _)) => f(b, op).is_some_and(|l| !l),
            Some((a, _)) => matches!(a, Action::Illegal),
        }
    }
}

pub type ConvertFn<'c> = Box<dyn for<'a> Fn(&Type<'a>) -> Option<Option<Vec<Type<'a>>>> + 'c>;

pub type RecConvertFn<'c> = Box<dyn for<'a> Fn(&dyn Fn(&Type<'a>) -> Option<Type<'a>>, &Type<'a>) -> Option<Option<Vec<Type<'a>>>> + 'c>;

enum Conversion<'c> {
    Plain(ConvertFn<'c>),
    Recursive(RecConvertFn<'c>),
}

pub type SourceMatFn<'c> = Box<dyn for<'r, 'a> Fn(&mut Rewriter<'r, 'a>, &Type<'a>, &[ValueId]) -> Option<ValueId> + 'c>;

pub type TargetMatFn<'c> = Box<dyn for<'r, 'a> Fn(&mut Rewriter<'r, 'a>, &[Type<'a>], &[ValueId], Option<&Type<'a>>) -> Option<Vec<ValueId>> + 'c>;

#[derive(Default)]
pub struct TypeConverter<'c> {
    conversions: Vec<Conversion<'c>>,
    sources: Vec<SourceMatFn<'c>>,
    targets: Vec<TargetMatFn<'c>>,
}

impl<'c> TypeConverter<'c> {
    pub fn conversion(&mut self, f: impl for<'a> Fn(&Type<'a>) -> Option<Option<Vec<Type<'a>>>> + 'c) -> &mut Self {
        self.conversions.push(Conversion::Plain(Box::new(f)));
        self
    }

    pub fn conversion_with(&mut self, f: impl for<'a> Fn(&dyn Fn(&Type<'a>) -> Option<Type<'a>>, &Type<'a>) -> Option<Option<Vec<Type<'a>>>> + 'c) -> &mut Self {
        self.conversions.push(Conversion::Recursive(Box::new(f)));
        self
    }

    pub fn source(&mut self, f: impl for<'r, 'a> Fn(&mut Rewriter<'r, 'a>, &Type<'a>, &[ValueId]) -> Option<ValueId> + 'c) -> &mut Self {
        self.sources.push(Box::new(f));
        self
    }

    pub fn target(&mut self, f: impl for<'r, 'a> Fn(&mut Rewriter<'r, 'a>, &[Type<'a>], &[ValueId], Option<&Type<'a>>) -> Option<Vec<ValueId>> + 'c) -> &mut Self {
        self.targets.push(Box::new(f));
        self
    }

    pub fn convert_types<'a>(&self, t: &Type<'a>) -> Option<Vec<Type<'a>>> {
        self.conversions
            .iter()
            .rev()
            .find_map(|c| match c {
                Conversion::Plain(f) => f(t),
                Conversion::Recursive(f) => f(&|x| self.convert(x), t),
            })?
    }

    pub fn convert<'a>(&self, t: &Type<'a>) -> Option<Type<'a>> {
        match self.convert_types(t)?.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    pub fn convert_all<'a>(&self, ts: &[Type<'a>]) -> Option<Vec<Type<'a>>> {
        let mut out = Vec::new();
        for t in ts {
            out.extend(self.convert_types(t)?);
        }
        Some(out)
    }

    pub fn is_legal(&self, t: &Type<'_>) -> bool {
        self.convert(t).as_ref() == Some(t)
    }

    pub fn is_legal_op(&self, b: &Body<'_>, op: OpId) -> bool {
        b[op].operands().iter().chain(&b[op].results).all(|v| self.is_legal(&b[*v].ty))
    }

    pub fn scf_structural_legal(&self, b: &Body<'_>, op: OpId) -> bool {
        let all = |vs: &[ValueId]| vs.iter().all(|v| self.is_legal(&b[*v].ty));
        match &*b[op].name() {
            "scf.for" | "scf.if" | "scf.index_switch" => all(&b[op].results),
            "scf.yield" => !b.parent_op(op).is_some_and(|p| (b[p].is::<scf_hand::For>() || b[p].is::<scf_hand::If>() || b[p].is::<scf_hand::While>() || b[p].is::<scf_hand::IndexSwitch>())) || all(&b[op].operands()),
            "scf.while" | "scf.condition" => self.is_legal_op(b, op),
            _ => true,
        }
    }

    pub fn is_signature_legal(&self, inputs: &[Type<'_>], results: &[Type<'_>]) -> bool {
        inputs.iter().chain(results).all(|t| self.is_legal(t))
    }

    pub fn block_signature<'a>(&self, b: &Body<'a>, block: BlockId) -> Option<SignatureConversion<'a>> {
        let mut sig = SignatureConversion::new(b[block].args.len());
        for (i, a) in b[block].args.iter().enumerate() {
            let types = self.convert_types(&b[*a].ty)?;
            if !types.is_empty() {
                sig.add_inputs(i, types);
            }
        }
        Some(sig)
    }

    pub fn materialize_source<'a>(&self, rw: &mut Rewriter<'_, 'a>, ty: &Type<'a>, inputs: &[ValueId]) -> Option<ValueId> {
        self.sources.iter().rev().find_map(|f| f(rw, ty, inputs))
    }

    fn materialize_target<'a>(&self, rw: &mut Rewriter<'_, 'a>, tys: &[Type<'a>], inputs: &[ValueId], original: Option<&Type<'a>>) -> Option<Vec<ValueId>> {
        self.targets.iter().rev().find_map(|f| f(rw, tys, inputs, original))
    }
}

#[derive(Debug, Clone)]
pub struct SignatureConversion<'a> {
    remapped: Vec<Option<InputMap>>,
    types: Vec<Type<'a>>,
}

#[derive(Debug, Clone)]
pub enum InputMap {
    New { at: usize, count: usize },
    Values(Vec<ValueId>),
}

impl<'a> SignatureConversion<'a> {
    pub fn new(n: usize) -> Self {
        Self { remapped: vec![None; n], types: Vec::new() }
    }

    pub fn add_inputs(&mut self, orig: usize, types: Vec<Type<'a>>) {
        self.remapped[orig] = Some(InputMap::New { at: self.types.len(), count: types.len() });
        self.types.extend(types);
    }

    pub fn add_new(&mut self, types: Vec<Type<'a>>) {
        self.types.extend(types);
    }

    pub fn remap_values(&mut self, orig: usize, values: Vec<ValueId>) {
        self.remapped[orig] = Some(InputMap::Values(values));
    }

    pub fn converted_types(&self) -> &[Type<'a>] {
        &self.types
    }

    pub fn mapping(&self, orig: usize) -> Option<&InputMap> {
        self.remapped.get(orig)?.as_ref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatKind {
    Source,
    Target,
}

#[derive(Debug, Clone)]
struct MatInfo<'a> {
    kind: MatKind,
    original: Option<Type<'a>>,
    converter: Option<usize>,
}

#[derive(Debug, Clone)]
enum Rewrite {
    ReplaceOp(OpId, Option<usize>),
    ReplaceValue(ValueId, Option<usize>),
}

#[derive(Debug, Clone, Default)]
pub struct ConvState<'a> {
    one: mlirformat::IdVec<ValueId, u32>,
    targets: Vec<Vec<ValueId>>,
    many: BTreeMap<Vec<ValueId>, Vec<ValueId>>,
    mapped_to: Bits,
    replaced_ops: Bits,
    ignored_ops: Bits,
    unresolved: BTreeMap<OpId, MatInfo<'a>>,
    rewrites: Vec<Rewrite>,
    new_ops: Vec<OpId>,
    modified_ops: Vec<OpId>,
    undo: Vec<Undo<'a>>,
    depth: u32,
    recording: bool,
    no_rollback: bool,
}

#[derive(Debug, Clone)]
enum Undo<'a> {
    One(ValueId, u32),
    Many(Vec<ValueId>, Option<Vec<ValueId>>),
    MappedTo(ValueId),
    ReplacedOp(OpId),
    Ignored(OpId),
    Unresolved(OpId, Option<MatInfo<'a>>),
}

#[derive(Debug)]
#[must_use = "a mark is closed by rollback or release"]
struct StateMark {
    undo: usize,
    rewrites: usize,
    targets: usize,
    new_ops: Vec<OpId>,
    modified_ops: Vec<OpId>,
}

impl<'a> Listener<'a> for ConvState<'a> {
    fn inserted(&mut self, _body: &Body<'a>, op: OpId) {
        if !self.new_ops.contains(&op) {
            self.new_ops.push(op);
        }
    }

    fn moved(&mut self, _body: &Body<'a>, _op: OpId) {}

    fn modified(&mut self, _body: &Body<'a>, op: OpId) {
        if !self.modified_ops.contains(&op) {
            self.modified_ops.push(op);
        }
    }

    fn record_replacement(&mut self, body: &Body<'a>, op: OpId, with: &[ValueId]) -> bool {
        if !self.recording {
            return false;
        }
        for (i, r) in body[op].results.iter().enumerate() {
            self.map(vec![*r], with.get(i).map_or_else(Vec::new, |w| vec![*w]));
        }
        self.rewrites.push(Rewrite::ReplaceOp(op, None));
        self.replace_ops(body.ops_in(op));
        true
    }
}

pub struct Plain<P>(pub P);

impl<P: crate::Pattern> ConversionPattern for Plain<P> {
    fn name(&self) -> &str {
        self.0.name()
    }

    fn root(&self) -> Option<&str> {
        self.0.root()
    }

    fn benefit(&self) -> u16 {
        self.0.benefit()
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>]) -> bool {
        cr.rw.listener.recording = true;
        let (ip, loc) = (cr.rw.ip, cr.rw.loc.clone());
        let matched = {
            let mut rw = Rewriter::new(&mut *cr.rw.body, &mut *cr.rw.listener);
            rw.ip = ip;
            rw.loc = loc;
            self.0.rewrite(&mut rw, op)
        };
        cr.rw.listener.recording = false;
        matched
    }
}

#[derive(Debug, Clone)]
struct Bits(mlirformat::IdVec<Word, u64>);

impl Default for Bits {
    fn default() -> Self {
        Self(mlirformat::IdVec::new(0))
    }
}

#[derive(Debug, Clone, Copy)]
struct Word(u32, u32);

impl mlirformat::Id for Word {
    fn seg(self) -> u32 {
        self.0
    }

    fn index(self) -> u32 {
        self.1
    }
}

impl Bits {
    fn word(i: impl mlirformat::Id) -> (Word, u64) {
        (Word(i.seg(), i.index() / 64), 1u64 << (i.index() % 64))
    }

    fn insert(&mut self, i: impl mlirformat::Id) -> bool {
        let (k, b) = Self::word(i);
        let w = self.0.get_mut(k);
        let new = *w & b == 0;
        *w |= b;
        new
    }

    fn remove(&mut self, i: impl mlirformat::Id) {
        let (k, b) = Self::word(i);
        if *self.0.get(k) & b != 0 {
            *self.0.get_mut(k) &= !b;
        }
    }

    fn contains(&self, i: impl mlirformat::Id) -> bool {
        let (k, b) = Self::word(i);
        self.0.get(k) & b != 0
    }
}

impl<'a> ConvState<'a> {
    fn map(&mut self, from: Vec<ValueId>, to: Vec<ValueId>) {
        for v in &to {
            if self.mapped_to.insert(*v) && self.depth > 0 {
                self.undo.push(Undo::MappedTo(*v));
            }
        }
        if let [v] = from[..] {
            self.targets.push(to);
            let old = core::mem::replace(self.one.get_mut(v), self.targets.len() as u32);
            if self.depth > 0 {
                self.undo.push(Undo::One(v, old));
            }
            return;
        }
        let old = self.many.insert(from.clone(), to);
        if self.depth > 0 {
            self.undo.push(Undo::Many(from, old));
        }
    }

    fn mapped(&self, vs: &[ValueId]) -> &[ValueId] {
        match vs {
            [v] => match *self.one.get(*v) {
                0 => &[],
                i => &self.targets[i as usize - 1],
            },
            _ => self.many.get(vs).map_or(&[][..], Vec::as_slice),
        }
    }

    fn replace_ops(&mut self, ops: impl IntoIterator<Item = OpId>) {
        for o in ops {
            if self.replaced_ops.insert(o) && self.depth > 0 {
                self.undo.push(Undo::ReplacedOp(o));
            }
        }
    }

    fn ignore(&mut self, ops: impl IntoIterator<Item = OpId>) {
        for o in ops {
            if self.ignored_ops.insert(o) && self.depth > 0 {
                self.undo.push(Undo::Ignored(o));
            }
        }
    }

    fn set_unresolved(&mut self, op: OpId, info: Option<MatInfo<'a>>) {
        let old = match info {
            Some(info) => self.unresolved.insert(op, info),
            None => self.unresolved.remove(&op),
        };
        if self.depth > 0 {
            self.undo.push(Undo::Unresolved(op, old));
        }
    }

    fn mark(&mut self) -> StateMark {
        self.depth += 1;
        StateMark { undo: self.undo.len(), rewrites: self.rewrites.len(), targets: self.targets.len(), new_ops: core::mem::take(&mut self.new_ops), modified_ops: core::mem::take(&mut self.modified_ops) }
    }

    fn rollback(&mut self, m: StateMark) {
        while self.undo.len() > m.undo {
            match self.undo.pop().expect("longer than the mark") {
                Undo::One(v, old) => self.one.set(v, old),
                Undo::Many(from, Some(old)) => {
                    self.many.insert(from, old);
                }
                Undo::Many(from, None) => {
                    self.many.remove(&from);
                }
                Undo::MappedTo(v) => {
                    self.mapped_to.remove(v);
                }
                Undo::ReplacedOp(o) => {
                    self.replaced_ops.remove(o);
                }
                Undo::Ignored(o) => {
                    self.ignored_ops.remove(o);
                }
                Undo::Unresolved(o, Some(info)) => {
                    self.unresolved.insert(o, info);
                }
                Undo::Unresolved(o, None) => {
                    self.unresolved.remove(&o);
                }
            }
        }
        self.rewrites.truncate(m.rewrites);
        self.targets.truncate(m.targets);
        self.new_ops = m.new_ops;
        self.modified_ops = m.modified_ops;
        self.close();
    }

    fn release(&mut self, _m: StateMark) {
        self.close();
    }

    fn close(&mut self) {
        self.depth -= 1;
        if self.depth == 0 {
            self.undo.clear();
        }
    }

    fn lookup_or_default(&self, b: &Body<'a>, from: ValueId, desired: &[Type<'a>], skip_pure: bool) -> Vec<ValueId> {
        let lookup = |vs: &[ValueId]| self.mapped(vs);
        let composed = |vs: &[ValueId]| -> Cow<'_, [ValueId]> {
            if let [v] = vs {
                return Cow::Borrowed(lookup(core::slice::from_ref(v)));
            }
            let mut next = Vec::with_capacity(vs.len());
            for v in vs {
                match lookup(core::slice::from_ref(v)) {
                    [] => next.push(*v),
                    r => next.extend_from_slice(r),
                }
            }
            if next != vs { Cow::Owned(next) } else { Cow::Borrowed(lookup(vs)) }
        };
        let pure = |vs: &[ValueId]| {
            let op = b.def_op(vs[0]);
            op.is_some() && vs.iter().all(|v| b.def_op(*v) == op) && b[op.expect("def")].get(PURE).is_some()
        };
        let from = [from];
        let mut desired_value = Cow::Borrowed(&[][..]);
        let mut current = Cow::Borrowed(&from[..]);
        let mut last_non_mat = current.clone();
        loop {
            let mut matched = b.types_are(&current, desired);
            if skip_pure {
                let p = pure(&current);
                matched &= !p;
                if !p {
                    last_non_mat = current.clone();
                }
            }
            if matched {
                desired_value = current.clone();
            }
            let next = composed(&current);
            if next.is_empty() {
                break;
            }
            current = next;
        }
        if !desired.is_empty() {
            return desired_value.into_owned();
        }
        if skip_pure {
            return last_non_mat.into_owned();
        }
        current.into_owned()
    }

    fn lookup_or_null(&self, b: &Body<'a>, from: ValueId, desired: &[Type<'a>]) -> Vec<ValueId> {
        let r = self.lookup_or_default(b, from, desired, false);
        if r == [from] || (!desired.is_empty() && !b.types_are(&r, desired)) {
            return Vec::new();
        }
        r
    }

    fn was_replaced(&self, op: OpId) -> bool {
        self.replaced_ops.contains(op)
    }

    fn is_ignored(&self, op: OpId) -> bool {
        self.was_replaced(op) || self.ignored_ops.contains(op)
    }
}

impl<'a> Body<'a> {
    fn insert_point_after(&self, v: ValueId) -> InsertPoint {
        match self[v].def {
            crate::Def::Result(op, _) => {
                let block = self[op].parent.expect("placed");
                InsertPoint { block, before: self.next_op(op) }
            }
            crate::Def::Arg(block, _) => InsertPoint { block, before: self.first_op(block) },
        }
    }

    fn insert_point_after_all(&self, vs: &[ValueId]) -> InsertPoint {
        let mut pt = self.insert_point_after(vs[0]);
        for v in &vs[1..] {
            let next = self.insert_point_after(*v);
            let later = if next.block == pt.block {
                match (next.before, pt.before) {
                    (_, None) => false,
                    (None, Some(_)) => true,
                    (Some(a), Some(b)) => self.is_before(b, a),
                }
            } else {
                true
            };
            if later {
                pt = next;
            }
        }
        pt
    }
}

pub trait ConversionPattern {
    fn name(&self) -> &str;

    fn root(&self) -> Option<&str>;

    fn benefit(&self) -> u16 {
        1
    }

    fn generated(&self) -> &[&str] {
        &[]
    }

    fn rewrite(&self, rw: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool;
}

#[derive(Default)]
pub struct ConversionPatterns<'p> {
    patterns: Vec<(Box<dyn ConversionPattern + 'p>, Option<usize>)>,
    converters: Vec<&'p TypeConverter<'p>>,
}

impl<'p> ConversionPatterns<'p> {
    pub fn converter(&mut self, tc: &'p TypeConverter<'p>) -> usize {
        self.converters.push(tc);
        self.converters.len() - 1
    }

    pub fn add(&mut self, p: impl ConversionPattern + 'p) -> &mut Self {
        self.patterns.push((Box::new(p), None));
        self
    }

    pub fn add_with(&mut self, tc: usize, p: impl ConversionPattern + 'p) -> &mut Self {
        self.patterns.push((Box::new(p), Some(tc)));
        self
    }

    pub fn is_empty(&self) -> bool {
        self.patterns.is_empty()
    }
}

pub struct ConversionRewriter<'r, 'a, 'p> {
    pub rw: Rewriter<'r, 'a, ConvState<'a>>,
    converters: &'r [&'p TypeConverter<'p>],
    pub current: Option<usize>,
}

impl<'r, 'a, 'p> core::ops::Deref for ConversionRewriter<'r, 'a, 'p> {
    type Target = Rewriter<'r, 'a, ConvState<'a>>;
    fn deref(&self) -> &Self::Target {
        &self.rw
    }
}

impl<'r, 'a, 'p> core::ops::DerefMut for ConversionRewriter<'r, 'a, 'p> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.rw
    }
}

impl<'r, 'a, 'p> ConversionRewriter<'r, 'a, 'p> {
    fn state(&mut self) -> &mut ConvState<'a> {
        self.rw.listener
    }

    fn state_ref(&self) -> &ConvState<'a> {
        self.rw.listener
    }

    pub fn type_converter(&self) -> Option<&'p TypeConverter<'p>> {
        self.current.map(|i| self.converters[i])
    }

    fn materialization(&mut self, kind: MatKind, ip: InsertPoint, loc: Option<Str<'a>>, to_map: Vec<ValueId>, inputs: &[ValueId], types: &[Type<'a>], original: Option<Type<'a>>, converter: Option<usize>, pure: bool) -> Vec<ValueId> {
        let mut data = OpData::named("builtin.unrealized_conversion_cast").operands(inputs);
        data.loc = loc;
        if pure {
            data.attributes.push(mlirformat::NamedAttr { name: PURE.into(), value: None });
        }
        let op = self.rw.body.create(data, types);
        match ip.before {
            Some(b) => self.rw.body.insert_before(op, b),
            None => self.rw.body.insert(op, ip.block, None),
        }
        let results = self.rw.body[op].results.clone();
        let st = self.state();
        st.set_unresolved(op, Some(MatInfo { kind, original, converter }));
        if !to_map.is_empty() && !st.no_rollback {
            st.map(to_map, results.clone().to_vec());
        }
        results.to_vec()
    }

    pub fn remap(&mut self, values: &[ValueId], loc: Option<Str<'a>>) -> Option<Vec<Vec<ValueId>>> {
        let mut out = Vec::new();
        for v in values {
            let Some(tc) = self.type_converter() else {
                out.push(self.state_ref().lookup_or_default(self.rw.body, *v, &[], true));
                continue;
            };
            let orig = self.rw.body[*v].ty.clone();
            let legal = tc.convert_types(&orig)?;
            if legal.is_empty() {
                out.push(Vec::new());
                continue;
            }
            let repl = self.state_ref().lookup_or_default(self.rw.body, *v, &legal, false);
            if !repl.is_empty() && self.rw.body.types_are(&repl, &legal) {
                out.push(repl);
                continue;
            }
            let repl = self.state_ref().lookup_or_default(self.rw.body, *v, &[], true);
            let ip = self.rw.body.insert_point_after_all(&repl);
            let current = self.current;
            let operand_loc = loc.clone().or_else(|| self.rw.body.value_loc(*v));
            out.push(self.materialization(MatKind::Target, ip, operand_loc, repl.clone(), &repl, &legal, Some(orig), current, false));
        }
        Some(out)
    }

    pub fn remapped(&mut self, v: ValueId) -> Option<ValueId> {
        self.remap(&[v], None)?.into_iter().next()?.first().copied()
    }

    pub fn replace(&mut self, op: OpId, values: Vec<Vec<ValueId>>) {
        if self.rw.ip.is_some_and(|ip| ip.before == Some(op)) {
            self.rw.set_after(op);
        }
        let results = self.rw.body[op].results.clone();
        let current = self.current;
        let nested = self.rw.body.ops_in(op);
        let st = self.state();
        for (r, v) in results.into_iter().zip(values) {
            st.map(vec![r], v);
        }
        st.rewrites.push(Rewrite::ReplaceOp(op, current));
        st.replace_ops(nested);
    }

    pub fn replace_values(&mut self, op: OpId, values: &[ValueId]) {
        self.replace(op, values.iter().map(|v| vec![*v]).collect());
    }

    /// Replaces `op` with the op struct `with`
    pub fn replace_by<O: Op<'a>>(&mut self, op: OpId, with: O) -> OpId {
        self.rw.set_before(op);
        let n = self.rw.emit(with);
        let results = self.rw.body[n].results.clone();
        self.replace_values(op, &results);
        n
    }

    pub fn replace_new(&mut self, op: OpId, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        self.rw.set_before(op);
        let n = self.rw.create(data, types);
        let results = self.rw.body[n].results.clone();
        self.replace_values(op, &results);
        n
    }

    pub fn terminator(&self, block: BlockId) -> Option<OpId> {
        self.rw.body.block_ops(block).iter().rev().copied().find(|o| !self.state_ref().was_replaced(*o))
    }

    pub fn erase(&mut self, op: OpId) {
        let n = self.rw.body[op].results.len();
        self.replace(op, vec![Vec::new(); n]);
    }

    pub fn replace_value(&mut self, from: ValueId, to: Vec<ValueId>) {
        let current = self.current;
        let st = self.state();
        st.map(vec![from], to);
        st.rewrites.push(Rewrite::ReplaceValue(from, current));
    }

    pub fn erase_block_recorded(&mut self, block: BlockId) {
        let ops: Vec<OpId> = self.rw.body.block_ops(block).iter().flat_map(|o| self.rw.body.ops_in(*o)).collect();
        self.rw.body.remove_block(block);
        self.state().replace_ops(ops);
    }

    pub fn modify(&mut self, op: OpId, f: impl FnOnce(&mut Body<'a>)) {
        f(self.rw.body);
        let st = self.state();
        if !st.modified_ops.contains(&op) {
            st.modified_ops.push(op);
        }
    }

    pub fn apply_signature_conversion(&mut self, block: BlockId, sig: &SignatureConversion<'a>, converter: Option<usize>) -> BlockId {
        let b = &*self.rw.body;
        let old_types = b.types(&b[block].args);
        if old_types == sig.types {
            return block;
        }
        let mut locs: Vec<Option<Str<'a>>> = vec![Some("unknown".into()); sig.types.len()];
        for (i, m) in sig.remapped.iter().enumerate() {
            if let Some(InputMap::New { at, count }) = m {
                for j in 0..*count {
                    locs[at + j] = b[b[block].args[i]].loc.clone();
                }
            }
        }
        let region = b[block].parent.expect("in region");
        let args: Vec<_> = sig.types.iter().cloned().zip(locs).collect();
        let new = self.rw.body.add_block(region, &args);
        let blocks = &mut self.rw.body[region].blocks;
        blocks.pop();
        let pos = blocks.iter().position(|x| *x == block).expect("in region");
        blocks.insert(pos + 1, new);
        self.rw.body.splice(block, None, new, None);
        for (t, s) in self.rw.body.predecessors(block) {
            self.rw.body[t].successors()[s] = new;
        }
        for (i, arg) in self.rw.body[block].args.clone().into_iter().enumerate() {
            match sig.remapped[i].clone() {
                None => {
                    let ty = self.rw.body[arg].ty.clone();
                    let loc = self.rw.body[arg].loc.clone();
                    let ip = InsertPoint { block: new, before: self.rw.body.first_op(new) };
                    let mat = self.materialization(MatKind::Source, ip, loc, Vec::new(), &[], &[ty], None, converter, false)[0];
                    self.replace_value_with(arg, vec![mat], converter);
                }
                Some(InputMap::Values(vs)) => self.replace_value_with(arg, vs, converter),
                Some(InputMap::New { at, count }) => {
                    let repl = self.rw.body[new].args[at..at + count].to_vec();
                    self.replace_value_with(arg, repl, converter);
                }
            }
        }
        self.rw.body.remove_block(block);
        new
    }

    fn replace_value_with(&mut self, from: ValueId, to: Vec<ValueId>, converter: Option<usize>) {
        let st = self.state();
        st.map(vec![from], to);
        st.rewrites.push(Rewrite::ReplaceValue(from, converter));
    }

    pub fn convert_region_types(&mut self, region: RegionId, converter: usize, entry: Option<&SignatureConversion<'a>>) -> Option<Option<BlockId>> {
        let tc = self.converters[converter];
        let blocks = self.rw.body[region].blocks.clone();
        let Some((&first, rest)) = blocks.split_first() else { return Some(None) };
        for b in rest {
            let sig = tc.block_signature(self.rw.body, *b)?;
            self.apply_signature_conversion(*b, &sig, Some(converter));
        }
        let sig = match entry {
            Some(s) => s.clone(),
            None => tc.block_signature(self.rw.body, first)?,
        };
        Some(Some(self.apply_signature_conversion(first, &sig, Some(converter))))
    }

    pub fn inline_block_before(&mut self, source: BlockId, dest: BlockId, before: Option<OpId>, args: &[ValueId]) {
        let current = self.current;
        for (a, v) in self.rw.body[source].args.clone().into_iter().zip(args) {
            self.replace_value_with(a, vec![*v], current);
        }
        self.rw.body.splice(source, None, dest, before);
        if self.rw.ip.is_some_and(|ip| ip.block == source) {
            self.rw.ip = Some(InsertPoint { block: dest, before });
        }
        self.rw.body.remove_block(source);
    }

    pub fn merge_blocks(&mut self, source: BlockId, dest: BlockId, args: &[ValueId]) {
        self.inline_block_before(source, dest, None, args);
    }

    pub fn inline_region(&mut self, region: RegionId, into: RegionId, before: Option<BlockId>) {
        self.rw.inline_region_before(region, into, before);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Partial,
    Full,
}

#[derive(Debug, Clone, Copy)]
pub struct ConversionConfig {
    pub rollback: bool,
    pub fold: bool,
    pub build_materializations: bool,
}

impl Default for ConversionConfig {
    fn default() -> Self {
        Self { rollback: true, fold: true, build_materializations: true }
    }
}

pub struct Converter<'x, 'c, 'p> {
    target: &'x ConversionTarget<'c>,
    patterns: &'x ConversionPatterns<'p>,
    config: ConversionConfig,
    order: BTreeMap<&'x str, Vec<usize>>,
    applied: BTreeSet<usize>,
}

impl<'x, 'c, 'p> Converter<'x, 'c, 'p> {
    pub fn new(target: &'x ConversionTarget<'c>, patterns: &'x ConversionPatterns<'p>, config: ConversionConfig) -> Self {
        let mut c = Self { target, patterns, config, order: BTreeMap::new(), applied: BTreeSet::new() };
        c.cost_model();
        c
    }

    fn cost_model(&mut self) {
        let pats = &self.patterns.patterns;
        let any_op = pats.iter().any(|(p, _)| p.root().is_none());
        let mut by_root: BTreeMap<&'x str, Vec<usize>> = BTreeMap::new();
        for (i, (p, _)) in pats.iter().enumerate() {
            let root = p.root().unwrap_or("");
            if !root.is_empty() && matches!(self.target.action(root), Some(Action::Legal)) {
                continue;
            }
            by_root.entry(root).or_default().push(i);
        }
        let mut depth: BTreeMap<&'x str, usize> = BTreeMap::new();
        for r in by_root.keys() {
            self.op_depth(r, &by_root, &mut depth, any_op);
        }
        for (root, mut idx) in by_root {
            let d = |i: usize| pats[i].0.generated().iter().map(|g| depth.get(*g).copied().unwrap_or(0) + 1).max().unwrap_or(1).max(1);
            if idx.len() > 1 && !any_op {
                idx.sort_by(|a, b| d(*a).cmp(&d(*b)).then(pats[*b].0.benefit().cmp(&pats[*a].0.benefit())));
            } else {
                idx.sort_by(|a, b| pats[*b].0.benefit().cmp(&pats[*a].0.benefit()));
            }
            self.order.insert(root, idx);
        }
    }

    fn op_depth(&self, op: &'x str, by_root: &BTreeMap<&'x str, Vec<usize>>, depth: &mut BTreeMap<&'x str, usize>, any_op: bool) -> usize {
        if any_op {
            return 0;
        }
        if let Some(d) = depth.get(op) {
            return *d;
        }
        let Some(pats) = by_root.get(op).filter(|p| !p.is_empty()) else { return 0 };
        depth.insert(op, usize::MAX - 1);
        let mut min = usize::MAX;
        for i in pats {
            let mut d = 1;
            for g in self.patterns.patterns[*i].0.generated() {
                d = d.max(self.op_depth(g, by_root, depth, any_op).saturating_add(1));
            }
            min = min.min(d);
        }
        depth.insert(op, min);
        min
    }

    fn patterns_for(&self, name: &str) -> Vec<usize> {
        let mut out: Vec<usize> = self.order.get(name).cloned().unwrap_or_default();
        if let Some(any) = self.order.get("") {
            out.extend(any);
            let pats = &self.patterns.patterns;
            out.sort_by(|a, b| pats[*b].0.benefit().cmp(&pats[*a].0.benefit()));
        }
        out
    }

    fn rewriter<'r, 'a>(&'r self, body: &'r mut Body<'a>, state: &'r mut ConvState<'a>) -> ConversionRewriter<'r, 'a, 'p> {
        ConversionRewriter { rw: Rewriter::typed(body, state), converters: &self.patterns.converters, current: None }
    }

    fn legalize<'a>(&mut self, body: &mut Body<'a>, state: &mut ConvState<'a>, op: OpId) -> bool {
        if state.is_ignored(op) {
            return true;
        }
        if let Some(recursive) = self.target.is_legal(body, op) {
            if recursive {
                state.ignore(body.ops_in(op).into_iter().skip(1));
            }
            return true;
        }
        if self.config.fold && self.legalize_with_fold(body, state, op) {
            return true;
        }
        self.legalize_with_pattern(body, state, op)
    }

    fn legalize_with_fold<'a>(&mut self, body: &mut Body<'a>, state: &mut ConvState<'a>, op: OpId) -> bool {
        if body.constant_value(op).is_some() {
            return false;
        }
        let (cp, mark) = (body.checkpoint(), state.mark());
        state.new_ops.clear();
        state.modified_ops.clear();
        match body.fold(op) {
            crate::Fold::Failed => {
                body.rollback(cp);
                state.rollback(mark);
                false
            }
            crate::Fold::InPlace => {
                state.new_ops.clear();
                state.modified_ops.clear();
                let ok = self.legalize(body, state, op);
                body.release(cp);
                state.release(mark);
                ok
            }
            crate::Fold::Results(results) => {
                let name = alloc::string::String::from(body[op].name());
                let types = body.types(&body[op].results.clone());
                let loc = body[op].loc();
                let mut values = Vec::new();
                let mut new_ops = Vec::new();
                for (r, ty) in results.into_iter().zip(&types) {
                    match r {
                        crate::Folded::Value(v) => values.push(v),
                        crate::Folded::Attr(a) => {
                            let Some(data) = body.materialize(&name, &a, ty) else {
                                body.rollback(cp);
                                state.rollback(mark);
                                return false;
                            };
                            let c = body.create_op(data);
                            body[c].set_loc(loc.clone());
                            body.insert_before(c, op);
                            values.push(body[c].results[0]);
                            new_ops.push(c);
                        }
                    }
                }
                {
                    let mut cr = self.rewriter(body, state);
                    cr.replace_values(op, &values);
                }
                state.new_ops.clear();
                state.modified_ops.clear();
                for c in new_ops {
                    if !self.legalize(body, state, c) {
                        body.rollback(cp);
                        state.rollback(mark);
                        return false;
                    }
                }
                body.release(cp);
                state.release(mark);
                true
            }
        }
    }

    fn legalize_with_pattern<'a>(&mut self, body: &mut Body<'a>, state: &mut ConvState<'a>, op: OpId) -> bool {
        let name = alloc::string::String::from(body[op].name());
        for i in self.patterns_for(&name) {
            if !self.applied.insert(i) {
                continue;
            }
            let (cp, mark) = (body.checkpoint(), state.mark());
            state.new_ops.clear();
            state.modified_ops.clear();
            let tc = self.patterns.patterns[i].1;
            let matched = {
                let mut cr = self.rewriter(body, state);
                cr.current = tc;
                cr.rw.set_before(op);
                let loc = cr.rw.body[op].loc();
                cr.rw.loc.clone_from(&loc);
                let operands = cr.rw.body[op].operands();
                match cr.remap(&operands, loc) {
                    Some(remapped) => self.patterns.patterns[i].0.rewrite(&mut cr, op, &remapped),
                    None => false,
                }
            };
            if !matched {
                body.rollback(cp);
                state.rollback(mark);
                self.applied.remove(&i);
                continue;
            }
            let new_ops = core::mem::take(&mut state.new_ops);
            let modified = core::mem::take(&mut state.modified_ops);
            let ok = modified.iter().all(|o| self.legalize(body, state, *o)) && new_ops.iter().all(|o| self.legalize(body, state, *o));
            self.applied.remove(&i);
            if ok {
                body.release(cp);
                state.release(mark);
                return true;
            }
            body.rollback(cp);
            state.rollback(mark);
        }
        false
    }

    fn convert_op<'a>(&mut self, body: &mut Body<'a>, state: &mut ConvState<'a>, op: OpId, mode: Mode) -> Result<(), Error> {
        if self.legalize(body, state, op) {
            return Ok(());
        }
        match mode {
            Mode::Full => Err(Error(format!("failed to legalize operation '{}'", body[op].name()))),
            Mode::Partial if self.target.is_illegal(body, op) => Err(Error(format!("failed to legalize operation '{}' that was explicitly marked illegal", body[op].name()))),
            Mode::Partial => Ok(()),
        }
    }

    fn collect(&self, body: &Body<'_>, op: OpId, out: &mut Vec<OpId>) {
        out.push(op);
        if self.target.is_legal(body, op) == Some(true) {
            return;
        }
        for r in &body[op].regions() {
            let Some(&entry) = body[*r].blocks.first() else { continue };
            for b in body.depth_first(entry) {
                for o in &body.block_ops(b) {
                    self.collect(body, *o, out);
                }
            }
        }
    }

    pub fn apply<'a>(&mut self, body: &mut Body<'a>, roots: &[OpId], mode: Mode) -> Result<(), Error> {
        let mut state = ConvState { no_rollback: !self.config.rollback, ..ConvState::default() };
        let mut ops = Vec::new();
        for r in roots {
            self.collect(body, *r, &mut ops);
        }
        let cp = body.checkpoint();
        let home = body.home;
        for op in ops {
            body.home = mlirformat::Id::seg(op);
            if let Err(e) = self.convert_op(body, &mut state, op, mode) {
                body.home = home;
                body.rollback(cp);
                return Err(e);
            }
        }
        body.home = home;
        body.release(cp);
        self.commit(body, &mut state);
        self.finish(body, &mut state)
    }

    fn replacement<'a>(&self, body: &mut Body<'a>, state: &mut ConvState<'a>, v: ValueId, converter: Option<usize>) -> Option<ValueId> {
        let ty = body[v].ty.clone();
        let repl = state.lookup_or_null(body, v, core::slice::from_ref(&ty));
        if let Some(r) = repl.first() {
            return Some(*r);
        }
        if body[v].uses.iter().all(|u| state.replaced_ops.contains(u.op)) && !state.mapped_to.contains(v) {
            return None;
        }
        let repl = state.lookup_or_null(body, v, &[]);
        let ip = if repl.is_empty() { body.insert_point_after(v) } else { body.insert_point_after_all(&repl) };
        let loc = body.value_loc(v);
        let pure = !repl.is_empty();
        let mut cr = self.rewriter(body, state);
        Some(cr.materialization(MatKind::Source, ip, loc, repl.clone(), &repl, &[ty], None, converter, pure)[0])
    }

    fn replace_uses<'a>(body: &mut Body<'a>, from: ValueId, repl: ValueId) {
        let after_def = body.def_op(repl);
        for u in body[from].uses.clone().into_iter().rev() {
            let ok = match after_def {
                None => true,
                Some(d) => body[u.op].parent != body[d].parent || body.is_before(d, u.op),
            };
            if ok {
                body.set_operand(u.op, u.index as usize, repl);
            }
        }
    }

    fn commit<'a>(&self, body: &mut Body<'a>, state: &mut ConvState<'a>) {
        let rewrites = state.rewrites.clone();
        let mut erase = Vec::new();
        for r in rewrites {
            match r {
                Rewrite::ReplaceOp(op, tc) => {
                    let results = body[op].results.clone();
                    let repls: Vec<_> = results.iter().map(|v| self.replacement(body, state, *v, tc)).collect();
                    for (v, repl) in results.into_iter().zip(repls) {
                        if let Some(repl) = repl {
                            body.replace_all_uses(v, repl);
                        }
                    }
                    erase.push(op);
                }
                Rewrite::ReplaceValue(v, tc) => {
                    if let Some(repl) = self.replacement(body, state, v, tc) {
                        Self::replace_uses(body, v, repl);
                    }
                }
            }
        }
        body.detach_all(&erase);
        for op in erase {
            body.walk(op, &mut |o| state.set_unresolved(o, None));
            body.drop_result_uses(op);
            body.erase(op);
        }
    }

    fn finish<'a>(&self, body: &mut Body<'a>, state: &mut ConvState<'a>) -> Result<(), Error> {
        let casts: Vec<OpId> = state.unresolved.keys().copied().filter(|o| body[*o].parent.is_some()).collect();
        let remaining = body.reconcile_casts(&casts);
        for c in &remaining {
            body[*c].remove(PURE);
        }
        if !self.config.build_materializations {
            return Ok(());
        }
        for c in remaining {
            let info = state.unresolved[&c].clone();
            let Some(tc) = info.converter.map(|i| self.patterns.converters[i]) else {
                return Err(Error("failed to legalize unresolved materialization".into()));
            };
            let inputs = body[c].operands();
            let types = body.types(&body[c].results.clone());
            let mut quiet = crate::Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            rw.set_before(c);
            let made = match info.kind {
                MatKind::Target => tc.materialize_target(&mut rw, &types, &inputs, info.original.as_ref()),
                MatKind::Source => tc.materialize_source(&mut rw, &types[0], &inputs).map(|v| vec![v]),
            };
            let Some(made) = made else {
                return Err(Error(format!("failed to legalize unresolved materialization from ({}) to ({}) that remained live after conversion", body.types(&inputs).iter().map(|t| format!("{t}")).collect::<Vec<_>>().join(", "), types.iter().map(|t| format!("{t}")).collect::<Vec<_>>().join(", "))));
            };
            rw.replace_op(c, &made);
        }
        Ok(())
    }
}

impl<'a> Body<'a> {
    pub fn value_loc(&self, v: ValueId) -> Option<Str<'a>> {
        match self[v].def {
            crate::Def::Result(op, _) => self[op].loc(),
            crate::Def::Arg(..) => self[v].loc.clone(),
        }
    }

    pub fn depth_first(&self, entry: BlockId) -> Vec<BlockId> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut stack = vec![(entry, 0usize)];
        seen.insert(entry);
        out.push(entry);
        while let Some((b, i)) = stack.pop() {
            if let Some(s) = self.successors(b).get(i).copied() {
                stack.push((b, i + 1));
                if seen.insert(s) {
                    out.push(s);
                    stack.push((s, 0));
                }
            }
        }
        out
    }

    pub fn reconcile_casts(&mut self, casts: &[OpId]) -> Vec<OpId> {
        let set: BTreeSet<OpId> = casts.iter().copied().collect();
        let input_cast = |b: &Body<'_>, c: OpId| -> Option<OpId> {
            let first = *b[c].operands().first()?;
            let ic = b.def_op(first).filter(|o| b[*o].is::<builtin::UnrealizedConversionCast>())?;
            (b[ic].results == b[c].operands()).then_some(ic)
        };
        let mut work: Vec<OpId> = casts.to_vec();
        while let Some(c) = work.pop() {
            let mut next = Some(c);
            while let Some(n) = next {
                if self.types(&self[n].operands()) == self.types(&self[c].results) {
                    if self[n].operands().iter().any(|v| self.def_op(*v) == Some(c)) {
                        break;
                    }
                    let (results, inputs) = (self[c].results.clone(), self[n].operands());
                    for (r, i) in results.into_iter().zip(inputs) {
                        self.replace_all_uses(r, i);
                    }
                    break;
                }
                next = input_cast(self, n);
            }
        }
        let mut live = BTreeSet::new();
        for c in casts {
            if live.contains(c) {
                continue;
            }
            let used_outside = self[*c].results.iter().any(|r| self[*r].uses.iter().any(|u| !self[u.op].is::<builtin::UnrealizedConversionCast>() || !set.contains(&u.op)));
            if used_outside {
                let mut stack = vec![*c];
                while let Some(o) = stack.pop() {
                    if live.insert(o) {
                        for v in &self[o].operands() {
                            if let Some(d) = self.def_op(*v).filter(|d| set.contains(d)) {
                                stack.push(d);
                            }
                        }
                    }
                }
            }
        }
        let mut remaining = Vec::new();
        for c in casts {
            if live.contains(c) {
                remaining.push(*c);
                continue;
            }
            self.drop_result_uses(*c);
            self.erase(*c);
        }
        remaining
    }
}

pub trait DialectInterfaces {
    type Env<'e>;

    fn dialects(&self) -> Vec<&'static str>;

    fn knows(&self, ns: &str) -> bool {
        self.dialects().contains(&ns)
    }

    fn populate<'p>(&self, ns: &str, patterns: &mut ConversionPatterns<'p>, tc: usize, env: &Self::Env<'p>);
}

#[allow(dead_code)]
pub(crate) trait FromOp {
    fn from_op(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> Self;
}

pub trait Replacement {
    fn replace(self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId) -> bool;
}

impl Replacement for ValueId {
    fn replace(self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId) -> bool {
        cr.replace_values(op, &[self]);
        true
    }
}

impl Replacement for Option<ValueId> {
    fn replace(self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId) -> bool {
        self.is_some_and(|v| v.replace(cr, op))
    }
}

impl Replacement for Vec<ValueId> {
    fn replace(self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId) -> bool {
        cr.replace_values(op, &self);
        true
    }
}

pub struct OptLowering<O> {
    pub root: &'static str,
    pub benefit: u16,
    pub opts: O,
    pub f: for<'r, 'a, 'p> fn(&mut ConversionRewriter<'r, 'a, 'p>, OpId, &[Vec<ValueId>], O) -> bool,
}

impl<O: Copy> ConversionPattern for OptLowering<O> {
    fn name(&self) -> &str {
        self.root
    }

    fn root(&self) -> Option<&str> {
        (self.root != Lowering::ANY).then_some(self.root)
    }

    fn benefit(&self) -> u16 {
        self.benefit
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        (self.f)(cr, op, operands, self.opts)
    }
}

impl<'a> ConversionRewriter<'_, 'a, '_> {
    pub fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.body[v].ty.clone()
    }

    pub fn converted_result(&self, op: OpId) -> Option<Type<'a>> {
        let r = self.rw.body[op].results[0];
        self.type_converter()?.convert(&self.rw.body[r].ty)
    }

    pub fn converted(&self, t: &Type<'a>) -> Option<Type<'a>> {
        self.type_converter()?.convert(t)
    }

    /// The first result of the op struct `T` of `operands` and result type `ty`, put at the
    /// insertion point
    pub fn gen1<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>) -> ValueId {
        self.rw.gen1::<T>(operands, ty)
    }

    /// The op struct `T` of `operands` and result types `types`, put at the insertion point
    pub fn gen_op<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>]) -> OpId {
        self.rw.gen_op::<T>(operands, types)
    }

    /// [`ConversionRewriter::gen1`] with attributes `attrs`
    pub fn gen1_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>, attrs: Vec<NamedAttr<'a>>) -> ValueId {
        self.rw.gen1_attrs::<T>(operands, ty, attrs)
    }

    /// [`ConversionRewriter::gen_op`] with attributes `attrs`
    pub fn gen_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<NamedAttr<'a>>) -> OpId {
        self.rw.gen_attrs::<T>(operands, types, attrs)
    }

    /// [`ConversionRewriter::replace_gen`] with attributes `attrs`
    pub fn replace_gen_attrs<T: Op<'a>>(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<NamedAttr<'a>>) -> OpId {
        self.rw.set_before(op);
        let n = self.rw.gen_attrs::<T>(operands, types, attrs);
        let results = self.rw.body[n].results.clone();
        self.replace_values(op, &results);
        n
    }

    /// [`ConversionRewriter::gen_attrs`], or what it folds to
    pub fn gen_or_fold_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<NamedAttr<'a>>) -> Vec<ValueId> {
        self.rw.gen_or_fold_attrs::<T>(operands, types, attrs)
    }

    /// [`ConversionRewriter::gen_op`], or what it folds to
    pub fn gen_or_fold<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>]) -> Vec<ValueId> {
        self.rw.gen_or_fold::<T>(operands, types)
    }

    /// [`ConversionRewriter::gen_op`] before `op`, `op`'s values replaced by its results
    pub fn replace_gen<T: Op<'a>>(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>]) -> OpId {
        self.rw.set_before(op);
        let n = self.rw.gen_op::<T>(operands, types);
        let results = self.rw.body[n].results.clone();
        self.replace_values(op, &results);
        n
    }

    pub fn build(&mut self, data: OpData<'a>, ty: Type<'a>) -> ValueId {
        let o = self.rw.create(data, &[ty]);
        self.rw.body[o].results[0]
    }

    pub fn emit<O: Op<'a>>(&mut self, op: O) -> ValueId {
        let o = self.rw.emit(op);
        self.rw.body[o].results[0]
    }

    pub fn one_to_one(operands: &[Vec<ValueId>]) -> Option<Vec<ValueId>> {
        operands.iter().map(|o| (o.len() == 1).then(|| o[0])).collect()
    }

    pub fn all_attrs(&self, op: OpId) -> Vec<NamedAttr<'a>> {
        self.rw.body[op].all_attrs()
    }
}

pub struct Lowering {
    pub root: &'static str,
    pub benefit: u16,
    pub f: LowerFn,
}

pub type LowerFn = for<'r, 'a, 'p> fn(&mut ConversionRewriter<'r, 'a, 'p>, OpId, &[Vec<ValueId>]) -> bool;

impl Lowering {
    pub const ANY: &'static str = "_";
}

impl ConversionPattern for Lowering {
    fn name(&self) -> &str {
        self.root
    }

    fn root(&self) -> Option<&str> {
        (self.root != Self::ANY).then_some(self.root)
    }

    fn benefit(&self) -> u16 {
        self.benefit
    }

    fn rewrite(&self, cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        (self.f)(cr, op, operands)
    }
}

use mlirformat::interfaces::types::Ofr;
use mlirformat::tensor;
use mlirformat::{bufferization, func};
mod analysis;

#[cfg(feature = "dialect.func")]
pub(crate) use analysis::{callee, func_arg_attr};
pub(crate) use analysis::{func_signature, return_ops};
mod driver;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error, Shaped, ShapedKind, StridedLayout, Type};

use crate::{Body, Def, OpId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};

pub(crate) use driver::{buffer_type_in, fold_to_buffer_to_tensor};
pub use driver::{bufferize_block_signature, buffer_of, buffer_type, cast_or_realloc, one_shot_bufferize, one_shot_module_bufferize, replace_with_buffers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferRelation {
    Unknown,
    Equivalent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AliasingValue {
    pub value: ValueId,
    pub relation: BufferRelation,
    pub definite: bool,
}

impl AliasingValue {
    pub const fn equivalent(value: ValueId) -> Self {
        Self { value, relation: BufferRelation::Equivalent, definite: true }
    }

    pub const fn unknown(value: ValueId, definite: bool) -> Self {
        Self { value, relation: BufferRelation::Unknown, definite }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AliasingOperand {
    pub operand: Operand,
    pub relation: BufferRelation,
    pub definite: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalysisHeuristic {
    BottomUp,
    TopDown,
    BottomUpFromTerminators,
    Fuzzer(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMapOption {
    Infer,
    Identity,
    FullyDynamic,
}

impl core::str::FromStr for LayoutMapOption {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::try_from(s)
    }
}

impl TryFrom<&str> for LayoutMapOption {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Error> {
        Ok(match s {
            "infer-layout-map" => Self::Infer,
            "identity-layout-map" => Self::Identity,
            "fully-dynamic-layout-map" => Self::FullyDynamic,
            _ => return Err(Error(alloc::format!("invalid layout map option: {s}"))),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemorySpaceOption {
    Default,
    MustInfer,
    Encoding,
}

/// `BufferizationOptions::CastFn`: the cast of buffer `value` to the buffer type `dest`, made at
/// the rewriter's insertion point
pub type CastFn = for<'r, 'a> fn(&mut Rewriter<'r, 'a>, Type<'a>, ValueId) -> ValueId;

#[derive(Debug, Clone)]
pub struct BufferizationOptions {
    pub allow_return_allocs_from_loops: bool,
    pub allow_unknown_ops: bool,
    pub heuristic: AnalysisHeuristic,
    pub copy_before_write: bool,
    pub dump_alias_sets: bool,
    pub function_boundary_layout: LayoutMapOption,
    pub unknown_layout: LayoutMapOption,
    pub memory_space: MemorySpaceOption,
    pub print_conflicts: bool,
    pub buffer_alignment: u64,
    pub test_analysis_only: bool,
    pub function_boundaries: bool,
    pub check_parallel_regions: bool,
    pub no_analysis_func_filter: Vec<String>,
    pub dialect_filter: Vec<String>,
    pub(crate) deny_funcs: Vec<String>,
    /// `castFn`: how buffers are cast, `memref.cast` (`defaultCreateCast`) when `None`
    pub cast: Option<CastFn>,
}

impl Default for BufferizationOptions {
    fn default() -> Self {
        Self {
            allow_return_allocs_from_loops: false,
            allow_unknown_ops: false,
            heuristic: AnalysisHeuristic::BottomUp,
            copy_before_write: false,
            dump_alias_sets: false,
            function_boundary_layout: LayoutMapOption::Infer,
            unknown_layout: LayoutMapOption::FullyDynamic,
            memory_space: MemorySpaceOption::Default,
            print_conflicts: false,
            buffer_alignment: 64,
            test_analysis_only: false,
            function_boundaries: false,
            check_parallel_regions: true,
            no_analysis_func_filter: Vec::new(),
            dialect_filter: Vec::new(),
            deny_funcs: Vec::new(),
            cast: None,
        }
    }
}

impl BufferizationOptions {
    /// `castFn` of `value` to `dest`
    pub fn cast<'a>(&self, rw: &mut Rewriter<'_, 'a>, dest: Type<'a>, value: ValueId) -> ValueId {
        match self.cast {
            Some(f) => f(rw, dest, value),
            None => {
                let source_ty = rw.body[value].ty.clone();
                rw.put(mlirformat::memref::CastOp { source: value, source_ty, dest, ..Default::default() })
            }
        }
    }

    pub fn allowed(&self, b: &Body<'_>, op: OpId) -> bool {
        let ns = b[op].name().split_once('.').map_or(&*b[op].name(), |(ns, _)| ns);
        if !self.function_boundaries && ns == "func" {
            return false;
        }
        if !self.deny_funcs.is_empty() {
            let mut f = Some(op);
            while let Some(x) = f.filter(|x| !b[*x].is::<func::FuncOp>()) {
                f = b.parent_op(x);
            }
            if f.and_then(|f| b.sym_name(f)).is_some_and(|n| self.deny_funcs.iter().any(|d| *d == n)) {
                return false;
            }
        }
        self.dialect_filter.is_empty() || self.dialect_filter.iter().any(|d| d == ns)
    }

    pub fn bufferizable<'a>(&self, b: &Body<'a>, op: OpId) -> Option<&'a dyn Bufferizable> {
        if !self.allowed(b, op) {
            return None;
        }
        b.ctx.interfaces.of(&b[op].name())?.bufferizable(&b[op].name())
    }

    pub fn default_memory_space<'a>(&self, tensor: &Shaped<'a>) -> Option<Option<Attribute<'a>>> {
        match self.memory_space {
            MemorySpaceOption::Default => Some(None),
            MemorySpaceOption::MustInfer => None,
            MemorySpaceOption::Encoding => Some(tensor.extras.first().cloned()),
        }
    }

    pub fn memref_type<'a>(&self, tensor: &Shaped<'a>, layout: Option<Attribute<'a>>, space: Option<Attribute<'a>>) -> Type<'a> {
        match layout {
            Some(l) => Self::memref(tensor, Some(l), space),
            None => match self.unknown_layout {
                LayoutMapOption::Identity => Self::memref(tensor, None, space),
                _ => Self::fully_dynamic(tensor, space),
            },
        }
    }

    pub fn memref<'a>(tensor: &Shaped<'a>, layout: Option<Attribute<'a>>, space: Option<Attribute<'a>>) -> Type<'a> {
        let space = space.map(|s| match s {
            Attribute::Int { lit, ty: Some(t) } if t == Type::int(64) => Attribute::Int { lit, ty: None },
            s => s,
        });
        let layout = layout.filter(|l| !mlirformat::AffineMap::try_from(l).is_ok_and(|m| m.syms == 0 && m.is_identity()));
        let extras = layout.into_iter().chain(space).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: tensor.shape.clone(), elem: tensor.elem.clone(), extras }))
    }

    /// `MemRefType::isValidElementType`: a builtin scalar, a memref or vector, or a type of a
    /// dialect saying it may be ([`Dialect::memref_element`](crate::Dialect::memref_element))
    pub fn valid_element(b: &Body<'_>, t: &Type<'_>) -> bool {
        const ELEMENT_TYPES: &[&str] = &["ptr.ptr"];
        match t {
            Type::Integer { .. } | Type::Index | Type::Float(_) | Type::Complex(_) => true,
            Type::Shaped(s) => s.kind != ShapedKind::Tensor,
            Type::Extended(e) => ELEMENT_TYPES.contains(&&*e.name) || b.ctx.interfaces.of(&e.name).is_some_and(|d| d.memref_element(e)),
            _ => false,
        }
    }

    pub fn fully_dynamic<'a>(tensor: &Shaped<'a>, space: Option<Attribute<'a>>) -> Type<'a> {
        let Some(shape) = &tensor.shape else { return Self::memref(tensor, None, space) };
        let layout = StridedLayout { strides: vec![mlirformat::Dim::DYNAMIC; shape.len()], offset: mlirformat::Dim::DYNAMIC };
        Self::memref(tensor, Some(layout.into()), space)
    }

    pub fn identity<'a>(tensor: &Shaped<'a>, space: Option<Attribute<'a>>) -> Type<'a> {
        Self::memref(tensor, None, space)
    }
}

pub trait Bufferizable: Sync {
    fn to_allocation(&self, _: &Body<'_>, _: ValueId) -> bool {
        false
    }

    fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
        true
    }

    fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
        true
    }

    fn elementwise(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: &[Operand]) -> bool {
        false
    }

    fn result_writes(&self, s: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
        s.default_result_writes(b, v)
    }

    fn must_in_place(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> bool {
        matches!(&b[b[op].operands()[i]].ty, Type::Shaped(s) if s.shape.is_none())
    }

    fn aliasing_values(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> Vec<AliasingValue> {
        Vec::new()
    }

    fn aliasing_operands(&self, s: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
        s.default_aliasing_operands(b, v)
    }

    fn resolve_conflicts(&self, rw: &mut Rewriter<'_, '_>, s: &AnalysisState<'_>, op: OpId) -> Result<(), Error> {
        s.resolve_tensor_conflicts(rw, op)
    }

    fn bufferize(&self, rw: &mut Rewriter<'_, '_>, _: &BufferizationOptions, op: OpId) -> Result<(), Error> {
        Err(Error(alloc::format!("'{}' op bufferize not implemented", rw.body[op].name())))
    }

    fn writable(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> bool {
        matches!(b[v].def, Def::Result(..))
    }

    fn not_conflicting(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand, _: Operand) -> bool {
        false
    }

    fn verify(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: OpId) -> Result<(), Error> {
        Ok(())
    }

    fn buffer_type<'a>(&self, o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
        AnalysisState::default_buffer_type(o, b, v, stack)
    }

    fn repetitive_region(&self, b: &Body<'_>, op: OpId, index: usize) -> bool {
        b.repetitive_region(op, index)
    }

    fn parallel_region(&self, _: &Body<'_>, _: OpId, _: usize) -> bool {
        false
    }

    fn tensor_semantics(&self, b: &Body<'_>, op: OpId) -> bool {
        b.default_tensor_semantics(op)
    }

    fn unstructured_control_flow(&self, _: &Body<'_>, _: OpId) -> bool {
        false
    }
}

pub fn is_tensor_type(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Tensor)
}

pub fn is_tensor(t: &Type<'_>) -> bool {
    match t {
        Type::Shaped(s) => s.kind == ShapedKind::Tensor,
        _ => false,
    }
}

impl Body<'_> {
    pub fn owner_of(&self, v: ValueId) -> OpId {
        match self[v].def {
            Def::Result(op, _) => op,
            Def::Arg(blk, _) => self.block_owner(blk).expect("a block in an op"),
        }
    }

    pub fn uses_of(&self, v: ValueId) -> Vec<Operand> {
        self[v].uses.iter().rev().map(|u| (u.op, u.index as usize)).collect()
    }

    pub fn tensor_operand(&self, (op, i): Operand) -> bool {
        is_tensor_type(&self[self[op].operands()[i]].ty)
    }

    pub fn default_tensor_semantics(&self, op: OpId) -> bool {
        self[op].regions().iter().any(|r| self[*r].blocks.iter().any(|blk| self[*blk].args.iter().any(|a| is_tensor(&self[*a].ty))))
            || self[op].results.iter().chain(self[op].operands().iter()).any(|v| is_tensor(&self[*v].ty))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TraversalConfig {
    pub always_include_leaves: bool,
    pub follow_equivalent_only: bool,
    pub follow_in_place_only: bool,
    pub follow_same_type_or_casts_only: bool,
    pub follow_unknown_ops: bool,
    pub revisit: bool,
}

impl Default for TraversalConfig {
    fn default() -> Self {
        Self { always_include_leaves: true, follow_equivalent_only: false, follow_in_place_only: false, follow_same_type_or_casts_only: false, follow_unknown_ops: false, revisit: false }
    }
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Classes {
    parent: BTreeMap<ValueId, ValueId>,
    members: BTreeMap<ValueId, Vec<ValueId>>,
}

impl Classes {
    pub(crate) fn insert(&mut self, v: ValueId) {
        self.parent.entry(v).or_insert(v);
        self.members.entry(v).or_insert_with(|| vec![v]);
    }

    fn leader(&self, mut v: ValueId) -> ValueId {
        while let Some(p) = self.parent.get(&v).copied().filter(|p| *p != v) {
            v = p;
        }
        v
    }

    pub(crate) fn union(&mut self, a: ValueId, b: ValueId) {
        self.insert(a);
        self.insert(b);
        let (la, lb) = (self.leader(a), self.leader(b));
        if la == lb {
            return;
        }
        let moved = self.members.remove(&lb).unwrap_or_default();
        self.members.entry(la).or_default().extend(moved);
        self.parent.insert(lb, la);
    }

    pub(crate) fn same(&self, a: ValueId, b: ValueId) -> bool {
        self.leader(a) == self.leader(b)
    }

    pub(crate) fn of(&self, v: ValueId) -> Vec<ValueId> {
        self.members.get(&self.leader(v)).cloned().unwrap_or_else(|| vec![v])
    }
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Funcs {
    pub(crate) analyzed: BTreeMap<OpId, bool>,
    pub(crate) equivalent: BTreeMap<OpId, BTreeMap<usize, usize>>,
    pub(crate) aliasing: BTreeMap<OpId, BTreeMap<usize, Vec<usize>>>,
    pub(crate) read: BTreeMap<OpId, BTreeSet<usize>>,
    pub(crate) written: BTreeMap<OpId, BTreeSet<usize>>,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct OneShot {
    pub(crate) funcs: Option<Funcs>,
    pub(crate) alias: Classes,
    pub(crate) equiv: Classes,
    pub(crate) inplace: BTreeSet<Operand>,
    pub(crate) undefined: BTreeSet<Operand>,
    pub(crate) definitions: BTreeMap<ValueId, Vec<ValueId>>,
}

pub struct AnalysisState<'o> {
    pub options: &'o BufferizationOptions,
    pub(crate) one_shot: Option<OneShot>,
}

impl<'o> AnalysisState<'o> {
    pub fn new(options: &'o BufferizationOptions) -> Self {
        Self { options, one_shot: None }
    }

    fn of<'a>(&self, b: &Body<'a>, op: OpId) -> Option<&'a dyn Bufferizable> {
        self.options.bufferizable(b, op)
    }

    pub fn aliasing_operands(&self, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
        let owner = b.owner_of(v);
        if let Some(i) = self.of(b, owner) {
            return i.aliasing_operands(self, b, v);
        }
        if let Def::Arg(blk, _) = b[v].def
            && b[b[blk].parent.expect("a region")].blocks.first() != Some(&blk)
        {
            return Vec::new();
        }
        let Def::Result(op, _) = b[v].def else { return Vec::new() };
        (0..b[op].operands().len()).filter(|i| b.tensor_operand((op, *i))).map(|i| AliasingOperand { operand: (op, i), relation: BufferRelation::Unknown, definite: false }).collect()
    }

    pub fn aliasing_values(&self, b: &Body<'_>, u: Operand) -> Vec<AliasingValue> {
        if let Some(i) = self.of(b, u.0) {
            return i.aliasing_values(self, b, u);
        }
        let op = u.0;
        let mut r: Vec<AliasingValue> = b[op].results.iter().filter(|v| is_tensor(&b[**v].ty)).map(|v| AliasingValue::unknown(*v, false)).collect();
        for reg in b[op].regions().iter() {
            if let Some(blk) = b[*reg].blocks.first() {
                r.extend(b[*blk].args.iter().filter(|a| is_tensor(&b[**a].ty)).map(|a| AliasingValue::unknown(*a, false)));
            }
        }
        r
    }

    pub fn reads(&self, b: &Body<'_>, u: Operand) -> bool {
        self.of(b, u.0).is_none_or(|i| i.reads(self, b, u))
    }

    pub fn writes(&self, b: &Body<'_>, u: Operand) -> bool {
        self.of(b, u.0).is_none_or(|i| i.writes(self, b, u))
    }

    pub fn alias_only(&self, b: &Body<'_>, u: Operand) -> bool {
        self.of(b, u.0).is_some_and(|i| !i.reads(self, b, u) && !i.writes(self, b, u) && !i.aliasing_values(self, b, u).is_empty())
    }

    pub fn value_writes(&self, b: &Body<'_>, v: ValueId) -> bool {
        let Def::Result(op, _) = b[v].def else { return true };
        self.of(b, op).is_none_or(|i| i.result_writes(self, b, v))
    }

    pub fn value_read(&self, b: &Body<'_>, v: ValueId) -> bool {
        let mut work = b.uses_of(v);
        let mut seen = BTreeSet::new();
        while let Some(u) = work.pop() {
            if !seen.insert(u) {
                continue;
            }
            if self.alias_only(b, u) {
                for a in self.aliasing_values(b, u) {
                    work.extend(b.uses_of(a.value));
                }
            }
            if self.reads(b, u) {
                return true;
            }
        }
        false
    }

    pub fn reverse_chain(&self, b: &Body<'_>, start: Operand, cond: &mut dyn FnMut(&Self, ValueId) -> bool, config: TraversalConfig, mut visited_operands: Option<&mut BTreeSet<Operand>>) -> Vec<ValueId> {
        let mut visited = BTreeSet::new();
        let mut result: Vec<ValueId> = Vec::new();
        let mut work: Vec<ValueId> = vec![b[start.0].operands()[start.1]];
        if let Some(vo) = visited_operands.as_deref_mut() {
            vo.insert(start);
        }
        let push = |r: &mut Vec<ValueId>, v: ValueId| {
            if !r.contains(&v) {
                r.push(v);
            }
        };
        while let Some(v) = work.pop() {
            if !config.revisit && visited.contains(&v) {
                if config.always_include_leaves {
                    push(&mut result, v);
                }
                continue;
            }
            visited.insert(v);
            if cond(self, v) {
                push(&mut result, v);
                continue;
            }
            if !config.follow_unknown_ops && self.of(b, b.owner_of(v)).is_none() {
                if config.always_include_leaves {
                    push(&mut result, v);
                }
                continue;
            }
            let aliases = self.aliasing_operands(b, v);
            if aliases.is_empty() {
                if config.always_include_leaves {
                    push(&mut result, v);
                }
                continue;
            }
            for a in aliases {
                let src = b[a.operand.0].operands()[a.operand.1];
                let cast = matches!(b[v].def, Def::Result(d, _) if b.implements::<dyn mlirformat::interfaces::cast_interfaces::CastOpInterface<'static, crate::BodyCx>>(d));
                if (config.follow_equivalent_only && a.relation != BufferRelation::Equivalent)
                    || (config.follow_in_place_only && !self.in_place(b, a.operand))
                    || (config.follow_same_type_or_casts_only && b[src].ty != b[v].ty && !cast)
                {
                    if config.always_include_leaves {
                        push(&mut result, v);
                    }
                    continue;
                }
                if !work.contains(&src) {
                    work.push(src);
                }
                if let Some(vo) = visited_operands.as_deref_mut() {
                    vo.insert(a.operand);
                }
            }
        }
        result
    }

    pub fn definitions(&self, b: &Body<'_>, u: Operand) -> Vec<ValueId> {
        let config = TraversalConfig { always_include_leaves: false, ..TraversalConfig::default() };
        self.reverse_chain(b, u, &mut |s, v| s.value_writes(b, v), config, None)
    }

    pub fn can_omit_copy(&self, b: &Body<'_>, u: Operand) -> bool {
        if self.undefined_contents(u) {
            return true;
        }
        if self.writes(b, u) && !self.reads(b, u) {
            return true;
        }
        !self.reads(b, u) && !self.aliasing_values(b, u).iter().any(|a| self.value_read(b, a.value))
    }

    pub fn in_place(&self, b: &Body<'_>, u: Operand) -> bool {
        match &self.one_shot {
            Some(o) => o.inplace.contains(&u),
            None => b[u.0].is::<bufferization::ToBufferOp>() || !self.writes(b, u),
        }
    }

    pub fn equivalent(&self, a: ValueId, b: ValueId) -> bool {
        self.one_shot.as_ref().is_some_and(|o| o.equiv.same(a, b))
    }

    pub fn aliasing(&self, a: ValueId, b: ValueId) -> bool {
        self.one_shot.as_ref().is_none_or(|o| o.alias.same(a, b))
    }

    pub fn alias_set(&self, v: ValueId) -> Vec<ValueId> {
        self.one_shot.as_ref().map_or_else(|| vec![v], |o| o.alias.of(v))
    }

    pub fn func_analyzed(&self, f: OpId) -> bool {
        self.funcs().is_some_and(|x| x.analyzed.get(&f) == Some(&true))
    }

    pub fn func_reads(&self, f: OpId, i: usize) -> bool {
        self.funcs().is_some_and(|x| x.read.get(&f).is_some_and(|r| r.contains(&i)))
    }

    pub fn func_writes(&self, f: OpId, i: usize) -> bool {
        self.funcs().is_some_and(|x| x.written.get(&f).is_some_and(|r| r.contains(&i)))
    }

    pub fn func_aliasing(&self, f: OpId, i: usize) -> Vec<usize> {
        self.funcs().and_then(|x| x.aliasing.get(&f)?.get(&i).cloned()).unwrap_or_default()
    }

    pub fn func_equivalent(&self, f: OpId, r: usize) -> Option<usize> {
        self.funcs().and_then(|x| x.equivalent.get(&f)?.get(&r).copied())
    }

    fn funcs(&self) -> Option<&Funcs> {
        self.one_shot.as_ref()?.funcs.as_ref()
    }

    pub fn undefined_contents(&self, u: Operand) -> bool {
        self.one_shot.as_ref().is_some_and(|o| o.undefined.contains(&u))
    }

    pub fn writable(&self, b: &Body<'_>, v: ValueId) -> bool {
        self.of(b, b.owner_of(v)).is_some_and(|i| i.writable(self, b, v))
    }

    pub fn default_result_writes(&self, b: &Body<'_>, v: ValueId) -> bool {
        let op = b.owner_of(v);
        let Some(i) = self.of(b, op) else { return true };
        let operands = i.aliasing_operands(self, b, v);
        if operands.is_empty() || operands.iter().any(|a| self.writes(b, a.operand)) {
            return true;
        }
        let config = TraversalConfig { always_include_leaves: false, ..TraversalConfig::default() };
        operands.iter().any(|a| !self.reverse_chain(b, a.operand, &mut |s, x| b.is_ancestor(op, b.owner_of(x)) && s.value_writes(b, x), config, None).is_empty())
    }

    pub fn default_aliasing_operands(&self, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
        let op = b.owner_of(v);
        let mut out = Vec::new();
        for i in 0..b[op].operands().len() {
            if !b.tensor_operand((op, i)) {
                continue;
            }
            for a in self.aliasing_values(b, (op, i)) {
                if a.value == v {
                    out.push(AliasingOperand { operand: (op, i), relation: a.relation, definite: a.definite });
                }
            }
        }
        out
    }

    pub fn default_buffer_type<'a>(o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
        let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
        if !BufferizationOptions::valid_element(b, &t.elem) {
            return Err(Error(alloc::format!("'{}' op cannot bufferize value of type '{}': element type '{}' is not a valid memref element type", b[b.owner_of(v)].name(), b[v].ty, t.elem)));
        }
        if let Def::Arg(..) = b[v].def {
            return Ok(o.memref_type(t, None, None));
        }
        let state = AnalysisState::new(o);
        let aliases = state.aliasing_operands(b, v);
        if let Some(a) = aliases.first().filter(|a| a.relation == BufferRelation::Equivalent) {
            return driver::buffer_type_in(o, b, b[a.operand.0].operands()[a.operand.1], stack);
        }
        match o.default_memory_space(t) {
            Some(space) => Ok(o.memref_type(t, None, space)),
            None => Err(Error(alloc::format!("'{}' op could not infer memory space", b[b.owner_of(v)].name()))),
        }
    }

    pub fn branch_aliasing_operands(b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
        let Def::Arg(blk, i) = b[v].def else { return Vec::new() };
        b.predecessors(blk)
            .into_iter()
            .filter_map(|(br, succ)| b.successor_operands(br, succ).and_then(|r| r.clone().nth(i as usize)).map(|k| AliasingOperand { operand: (br, k), relation: BufferRelation::Equivalent, definite: false }))
            .collect()
    }

    pub fn unstructured_buffer_type<'a>(o: &BufferizationOptions, b: &Body<'a>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'a>, Error> {
        let Def::Arg(blk, i) = b[v].def else { return Self::default_buffer_type(o, b, v, stack) };
        let op = b.owner_of(v);
        let Type::Shaped(t) = &b[v].ty else { return Err(Error("expected a tensor".into())) };
        let space = |t: &Type<'a>| match t {
            Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
            _ => None,
        };
        let mut found: Option<Type<'a>> = None;
        for (br, succ) in b.predecessors(blk) {
            let Some(range) = b.successor_operands(br, succ) else { continue };
            let Some(k) = range.clone().nth(i as usize) else { continue };
            let fv = b[br].operands()[k];
            if stack.contains(&fv) {
                continue;
            }
            let caller = if is_tensor(&b[fv].ty) { driver::buffer_type_in(o, b, fv, stack)? } else { b[fv].ty.clone() };
            found = Some(match found {
                None => caller,
                Some(f) if f == caller => f,
                Some(f) if space(&f) != space(&caller) => return Err(Error(alloc::format!("'{}' op incoming operands of block argument have inconsistent memory spaces", b[op].name()))),
                Some(f) => BufferizationOptions::fully_dynamic(t, space(&f)),
            });
        }
        found.ok_or_else(|| Error(alloc::format!("'{}' op could not infer buffer type of block argument", b[op].name())))
    }

    pub fn resolve_tensor_conflicts(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> Result<(), Error> {
        let b = &*rw.body;
        let mut out_of_place_operands: Vec<(usize, bool)> = Vec::new();
        let mut out_of_place_values: Vec<(ValueId, bool)> = Vec::new();
        for i in 0..b[op].operands().len() {
            let u = (op, i);
            if !matches!(&b[b[op].operands()[i]].ty, Type::Shaped(s) if s.kind == ShapedKind::Tensor) || self.in_place(b, u) {
                continue;
            }
            if matches!(&b[b[op].operands()[i]].ty, Type::Shaped(s) if s.shape.is_none()) {
                return Err(Error(alloc::format!("'{}' op copying of unranked tensors is not implemented", b[op].name())));
            }
            let aliases = self.aliasing_values(b, u);
            let single = match aliases.as_slice() {
                [a] if matches!(b[a.value].def, Def::Result(..)) && !self.writes(b, u) && self.aliasing_operands(b, a.value).len() == 1 && matches!(&b[a.value].ty, Type::Shaped(s) if s.shape.is_some()) => Some(a.value),
                _ => None,
            };
            let copy = !self.can_omit_copy(b, u);
            match single {
                Some(v) => out_of_place_values.push((v, copy)),
                None => out_of_place_operands.push((i, copy)),
            }
        }
        rw.set_before(op);
        for (i, copy) in out_of_place_operands {
            let v = rw.body[op].operands()[i];
            let t = self.allocate_tensor_for(rw, v, copy)?;
            rw.modify(op, |b| b.set_operand(op, i, t));
        }
        rw.set_after(op);
        for (v, copy) in out_of_place_values {
            let t = self.allocate_tensor_for(rw, v, copy)?;
            let alloc = rw.body.owner_of(t);
            for (user, k) in rw.body.uses_of(v) {
                if user == alloc || rw.body[user].is::<tensor::DimOp>() {
                    continue;
                }
                rw.modify(user, |b| b.set_operand(user, k, t));
            }
        }
        Ok(())
    }

    pub fn allocate_tensor_for(&self, rw: &mut Rewriter<'_, '_>, v: ValueId, copy: bool) -> Result<ValueId, Error> {
        let Type::Shaped(t) = rw.body[v].ty.clone() else { return Err(Error("expected a shaped value".into())) };
        let shape = t.dims().unwrap_or_default();
        let mut dynamic: Vec<ValueId> = Vec::new();
        if !copy {
            let mut reified = false;
            if let Def::Result(owner, k) = rw.body[v].def
                && let Some(shapes) = rw.reify(owner)
            {
                reified = true;
                let sizes = shapes[k as usize].clone();
                for (d, s) in shape.iter().zip(sizes) {
                    if *d == mlirformat::Dim::DYNAMIC {
                        dynamic.push(rw.value_of(s));
                    }
                }
            }
            if !reified {
                for (d, s) in shape.iter().enumerate() {
                    if *s == mlirformat::Dim::DYNAMIC {
                        let k = rw.value_of(Ofr::C(d as i64));
                        let dim = rw.emit(tensor::DimOp { source: v, index: k, source_ty: rw.body[v].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() });
                        dynamic.push(rw.body[dim].results[0]);
                    }
                }
            }
        }
        let ty = Type::Shaped(t.clone());
        let mut memory_space = None;
        if !copy {
            let buffer = driver::buffer_type_in(self.options, rw.body, v, &mut Vec::new())?;
            let space = match &buffer {
                Type::Shaped(m) => m.extras.iter().find(|a| !a.is_layout()).cloned(),
                _ => None,
            };
            let space = match space {
                Some(s) => Some(s),
                None => self.options.default_memory_space(&t).flatten(),
            };
            memory_space = space;
        }
        let copy = if copy { alloc::vec![v] } else { Vec::new() };
        Ok(rw.put(bufferization::AllocTensorOp { dynamic_sizes: dynamic, copy, memory_space, dynamic_sizes_ty: Type::Index, size_hint_ty: Type::Index, result: ty, ..Default::default() }))
    }
}

//! Analyses: memory effect queries and dominance (upstream `mlir/Analysis`,
//! `SideEffectInterfaces`, `Dominance`)

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{BlockId, Def, Effect, EffectKind, EffectOn, Effects, OpId, RegionId, Registry, ValueId, SSA};

/// Whether `op` has no memory effect of its own, as its `MemoryEffectOpInterface` computes or
/// else its declaration says (`effects(..)` empty, or recursive effects and nothing inside with
/// one). An op whose effects are `Custom` or `Unknown` and not computed is taken to have some.
pub fn has_no_effect<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    let traits = &ssa.spec(op).traits;
    let own = match (mlirformat::op_effects(ssa, op), traits.effects) {
        (Some(computed), _) => computed.is_empty(),
        (None, Effects::Known(e)) => e.is_empty(),
        (None, Effects::Unknown | Effects::Custom) => traits.set.has_recursive_memory_effects,
    };
    if !own {
        return false;
    }
    if !traits.set.has_recursive_memory_effects {
        return ssa.regions(op).is_empty();
    }
    ssa.preorder(op).skip(1).all(|o| ssa.spec(o).traits.set.has_recursive_memory_effects || own_effect_free(ssa, o))
}

/// Whether `op` has no effect of its own: none computed, or (not computing them) none declared
fn own_effect_free<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    match mlirformat::op_effects(ssa, op) {
        Some(computed) => computed.is_empty(),
        None => matches!(ssa.spec(op).traits.effects, Effects::Known(e) if e.is_empty()),
    }
}

/// Whether `op` has no memory effect, nor the ops inside where its effects are recursive
/// (upstream `isMemoryEffectFree`): an op whose effects are neither computed nor declared has
/// some
pub fn is_memory_effect_free<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    let traits = &ssa.spec(op).traits;
    let recursive = traits.set.has_recursive_memory_effects;
    let computed = mlirformat::op_effects(ssa, op);
    match (computed, traits.effects) {
        (Some(c), _) if !c.is_empty() => return false,
        (Some(_), _) if !recursive => return true,
        (Some(_), _) => {}
        (None, Effects::Known(e)) if !e.is_empty() => return false,
        (None, Effects::Known(_)) if !recursive => return true,
        (None, Effects::Known(_)) => {}
        (None, Effects::Unknown | Effects::Custom) if !recursive => return false,
        (None, Effects::Unknown | Effects::Custom) => {}
    }
    ssa.regions(op).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).all(|o| is_memory_effect_free(ssa, o))
}

/// Whether `op` can run where it may not have (upstream `isSpeculatable`): always, by its
/// `AlwaysSpeculatableImplTrait`; with the ops inside, by its `RecursivelySpeculatableImplTrait`;
/// else as its `ConditionallySpeculatable` says (an op of neither is not)
pub fn is_speculatable<'a, O: mlirformat::Registry<'a> + mlirformat::ConditionallySpeculatableOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    use mlirformat::Speculatability as S;
    let set = &ssa.spec(op).traits.set;
    let s = if set.always_speculatable_impl_trait {
        S::Speculatable
    } else if set.recursively_speculatable_impl_trait {
        S::RecursivelySpeculatable
    } else {
        mlirformat::speculatability(ssa, op).unwrap_or(S::NotSpeculatable)
    };
    match s {
        S::Speculatable => true,
        S::RecursivelySpeculatable => ssa.regions(op).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).all(|o| is_speculatable(ssa, o)),
        S::NotSpeculatable => false,
    }
}

/// The memory effects of `op`, as its `MemoryEffectOpInterface` computes them or else as
/// declared, with those of the ops inside when its effects are recursive (upstream
/// `getEffectsRecursively`); `None` when they are not known
pub fn effects<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Effect>> {
    let mut out = Vec::new();
    let mut stack = alloc::vec![op];
    while let Some(o) = stack.pop() {
        let t = &ssa.spec(o).traits;
        match (t.effects, mlirformat::op_effects(ssa, o)) {
            (_, Some(computed)) => out.extend(computed.iter().map(|e| effect_of(ssa, o, e))),
            (Effects::Known(e), None) => out.extend_from_slice(e),
            (Effects::Unknown | Effects::Custom, None) if t.set.has_recursive_memory_effects => {}
            (Effects::Unknown | Effects::Custom, None) => return None,
        }
        // what is inside an op whose effects are not recursive is its own business
        if t.set.has_recursive_memory_effects {
            for &r in ssa.regions(o) {
                for &b in ssa.blocks(r) {
                    stack.extend(ssa.block_ops(b));
                }
            }
        }
    }
    Some(out)
}

/// An effect `op` computed, as a declared one: on the operand or result it names (the op where
/// it is neither), of its resource's name
fn effect_of<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, e: &mlirformat::EffectInstance) -> Effect {
    let position = |vs: &[ValueId], v: ValueId| vs.iter().position(|x| *x == v).map(|i| i as u32);
    let on = match e.value {
        Some(v) => match (position(ssa.operands(op), v), position(ssa.results(op), v)) {
            (Some(i), _) => EffectOn::Operand(i),
            (None, Some(i)) => EffectOn::Result(i),
            (None, None) => EffectOn::Op,
        },
        None => EffectOn::Op,
    };
    use mlirformat::Resource as R;
    let resource = match e.resource {
        R::Default => "DefaultResource",
        R::AutomaticAllocationScope => "AutomaticAllocationScopeResource",
        R::Test => "TestResource",
        R::TestNonAddressable => "TestNonAddressableResource",
        R::TestNonAddressableSubA => "TestNonAddressableSubAResource",
        R::TestNonAddressableSubB => "TestNonAddressableSubBResource",
        R::TestNonAddressableA => "TestNonAddressableAResource",
        R::TestNonAddressableB => "TestNonAddressableBResource",
        R::AccRuntimeCounters => "RuntimeCounters",
        R::AccConstruct => "ConstructResource",
        R::AccCurrentDeviceId => "CurrentDeviceIdResource",
    };
    Effect { kind: e.kind, on, resource }
}

/// Whether every effect of `op` (recursively) is of kind `kind`; an op of unknown effects has
/// others
pub fn has_only_effect<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, kind: EffectKind) -> bool {
    effects(ssa, op).is_some_and(|e| e.iter().all(|x| x.kind == kind))
}

/// Whether two effects can touch the same thing: the same resource (an effect on a value of
/// unknown place may alias any of its resource)
pub fn may_conflict(a: &Effect, b: &Effect) -> bool {
    a.resource == b.resource
}

/// Whether the values in `region` follow SSA dominance: not a graph region (upstream
/// `RegionKindInterface`: an op with `HasOnlyGraphRegion` has graph regions)
pub fn has_ssa_dominance<O: Registry>(ssa: &SSA<'_, O>, region: RegionId) -> bool {
    ssa.region_parent(region).is_none_or(|p| !ssa.spec(p).traits.set.has_only_graph_region)
}

/// Whether `op` can go with nothing changing: no result used, not a terminator, no memory effect
/// (upstream `isOpTriviallyDead`)
pub fn is_trivially_dead<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    if ssa.parent_block(op).is_none() || ssa.spec(op).traits.set.is_terminator {
        return false;
    }
    if ssa.results(op).iter().any(|v| ssa.has_uses(*v)) {
        return false;
    }
    has_no_effect(ssa, op)
}

/// Which blocks dominate which, region by region (upstream `DominanceInfo`). Built once for the
/// IR as it is; a change to the blocks of a region makes it stale.
#[derive(Debug, Clone, Default)]
pub struct Dominance {
    /// Each region's blocks, by their place in reverse postorder from the entry block, with the
    /// immediate dominator's place (the entry is its own; a block not reached has none)
    regions: BTreeMap<RegionId, RegionDom>,
}

#[derive(Debug, Clone, Default)]
struct RegionDom {
    order: BTreeMap<BlockId, usize>,
    idom: Vec<usize>,
}

impl RegionDom {
    fn of<O: Registry>(ssa: &SSA<'_, O>, r: RegionId) -> Self {
        let blocks = ssa.blocks(r);
        let Some(&entry) = blocks.first() else { return Self::default() };
        // reverse postorder over the successors of each block's terminator
        let mut post = Vec::new();
        let mut seen = alloc::collections::BTreeSet::new();
        let mut stack: Vec<(BlockId, usize)> = alloc::vec![(entry, 0)];
        seen.insert(entry);
        while let Some((b, i)) = stack.pop() {
            let succs: &[BlockId] = ssa.last_op(b).map_or(&[], |t| ssa.successors(t));
            if i < succs.len() {
                stack.push((b, i + 1));
                let s = succs[i];
                if seen.insert(s) {
                    stack.push((s, 0));
                }
            } else {
                post.push(b);
            }
        }
        post.reverse();
        let order: BTreeMap<BlockId, usize> = post.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        let preds: Vec<Vec<usize>> = post.iter().map(|b| ssa.preds(*b).iter().filter_map(|u| ssa.parent_block(u.op)).filter_map(|p| order.get(&p).copied()).collect()).collect();
        // Cooper, Harvey, Kennedy: "A Simple, Fast Dominance Algorithm"
        const NONE: usize = usize::MAX;
        let mut idom = alloc::vec![NONE; post.len()];
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for b in 1..post.len() {
                let mut new = NONE;
                for &p in &preds[b] {
                    if idom[p] == NONE {
                        continue;
                    }
                    new = if new == NONE { p } else { Self::meet(&idom, p, new) };
                }
                if new != idom[b] {
                    idom[b] = new;
                    changed = true;
                }
            }
        }
        Self { order, idom }
    }

    fn meet(idom: &[usize], mut a: usize, mut b: usize) -> usize {
        while a != b {
            while a > b {
                a = idom[a];
            }
            while b > a {
                b = idom[b];
            }
        }
        a
    }

    /// Whether `a` dominates `b` (both of this region; a block not reached dominates nothing and
    /// is dominated by everything, as upstream)
    fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        let (Some(&ia), Some(&ib)) = (self.order.get(&a), self.order.get(&b)) else {
            return !self.order.contains_key(&b);
        };
        let mut x = ib;
        loop {
            if x == ia {
                return true;
            }
            if x == 0 || self.idom[x] == usize::MAX {
                return false;
            }
            x = self.idom[x];
        }
    }
}

impl Dominance {
    /// The dominance of every region inside `root`
    pub fn new<O: Registry>(ssa: &SSA<'_, O>, root: OpId) -> Self {
        let mut regions = BTreeMap::new();
        for op in ssa.preorder(root) {
            for &r in ssa.regions(op) {
                regions.insert(r, RegionDom::of(ssa, r));
            }
        }
        Self { regions }
    }

    /// The blocks of `region` that block `b` immediately dominates, in the region's reverse
    /// postorder (the children of `b` in the dominator tree)
    pub fn children(&self, region: RegionId, b: BlockId) -> Vec<BlockId> {
        let Some(d) = self.regions.get(&region) else { return Vec::new() };
        let Some(&ib) = d.order.get(&b) else { return Vec::new() };
        let mut out: Vec<(usize, BlockId)> = d.order.iter().filter(|(_, i)| **i != ib && d.idom[**i] == ib).map(|(blk, i)| (*i, *blk)).collect();
        out.sort_unstable();
        out.into_iter().map(|(_, blk)| blk).collect()
    }

    /// Whether block `a` dominates block `b`: `b`'s region, or a region around it, is `a`'s,
    /// and there `a` dominates the block holding `b`
    pub fn dominates_block<O: Registry>(&self, ssa: &SSA<'_, O>, a: BlockId, b: BlockId) -> bool {
        let Some(ra) = ssa.block_parent(a) else { return false };
        let mut b = b;
        loop {
            let Some(rb) = ssa.block_parent(b) else { return false };
            if rb == ra {
                return self.regions.get(&ra).is_none_or(|d| d.dominates(a, b));
            }
            let Some(owner) = ssa.region_parent(rb) else { return false };
            let Some(up) = ssa.parent_block(owner) else { return false };
            b = up;
        }
    }

    /// Whether op `a` comes before op `b` on every path to it, `b` not being `a` nor inside it
    /// (upstream `properlyDominates`)
    pub fn properly_dominates<O: Registry>(&self, ssa: &SSA<'_, O>, a: OpId, b: OpId) -> bool {
        let Some(ba) = ssa.parent_block(a) else { return false };
        // `b`, or the op around it that is in `a`'s region
        let mut b = b;
        loop {
            if b == a {
                return false;
            }
            let Some(bb) = ssa.parent_block(b) else { return false };
            if ssa.block_parent(bb) == ssa.block_parent(ba) {
                return if bb == ba { ssa.is_before(a, b) } else { self.dominates_block(ssa, ba, bb) };
            }
            match ssa.block_parent_op(bb) {
                Some(up) => b = up,
                None => return false,
            }
        }
    }

    /// Whether value `v` is available at op `user`: it is defined before it on every path
    pub fn dominates_use<O: Registry>(&self, ssa: &SSA<'_, O>, v: ValueId, user: OpId) -> bool {
        match ssa.def(v) {
            Def::Result(d, _) => self.properly_dominates(ssa, d, user),
            Def::Arg(b, _) => ssa.parent_block(user).is_some_and(|ub| self.dominates_block(ssa, b, ub)),
            // a placeholder a reader has not defined yet: defined nowhere, so before nothing
            Def::Forward => false,
        }
    }
}

// ---- memref layouts, reshapes, the data layout (upstream `MemRefUtils`, `DataLayoutInterfaces`) ----

/// The discardable attribute `name` of `op` (the data layout spec a module carries)
fn discardable<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    ssa.attrs(op).iter().find(|a| a.name.as_ref() == name).and_then(|a| a.value.clone())
}

use alloc::string::String;

use mlircontext::{Attribute, Dim, Shaped, ShapedKind, StridedLayout, Type};
use mlirformat::llvm::LlvmType;

pub trait MemrefLayout {
    fn strides_and_offset(&self) -> Option<(Vec<i64>, i64)>;

    fn identity_layout(&self) -> bool;

    fn contiguous_row_major(&self) -> bool;
}

pub trait MemrefReshape<'a> {
    fn guaranteed_collapsible(&self, groups: &[Vec<i64>]) -> bool;

    fn collapsed(&self, groups: &[Vec<i64>]) -> Option<Type<'a>>;

    fn expanded(&self, shape: &[i64], groups: &[Vec<i64>]) -> Option<Type<'a>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Saturated(Option<i64>);

impl From<i64> for Saturated {
    fn from(v: i64) -> Self {
        Self((v != Dim::DYNAMIC).then_some(v))
    }
}

impl From<Saturated> for i64 {
    fn from(s: Saturated) -> i64 {
        s.0.unwrap_or(Dim::DYNAMIC)
    }
}

impl core::ops::Mul for Saturated {
    type Output = Self;

    fn mul(self, o: Self) -> Self {
        match (self.0, o.0) {
            (Some(0), _) | (_, Some(0)) => Self(Some(0)),
            (Some(a), Some(b)) => Self(Some(a * b)),
            _ => Self(None),
        }
    }
}

struct Reshaped;

impl Reshaped {
    fn memref<'a>(src: &Shaped<'a>, shape: &[i64], layout: Option<StridedLayout>) -> Type<'a> {
        let space = src.extras.iter().find(|a| !a.is_layout()).cloned();
        let extras = layout.map(Attribute::from).into_iter().chain(space).collect();
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape.iter().map(|d| Dim::from(*d)).collect()), elem: src.elem.clone(), extras }))
    }

    fn collapsed_layout(src: &Shaped<'_>, groups: &[Vec<i64>], strict: bool) -> Option<StridedLayout> {
        let shape = src.dims()?;
        let (strides, offset) = src.strides_and_offset()?;
        let mut out = Vec::with_capacity(groups.len());
        for g in groups {
            let mut r = g.as_slice();
            while shape[*r.last()? as usize] == 1 && r.len() > 1 {
                r = &r[..r.len() - 1];
            }
            let last = *r.last()? as usize;
            out.push(if shape[last] != Dim::DYNAMIC || r.len() == 1 { strides[last] } else { Dim::DYNAMIC });
        }
        for (k, g) in groups.iter().enumerate().rev() {
            let mut stride = Saturated::from(out[k]);
            for idx in g.iter().skip(1).rev() {
                let idx = *idx as usize;
                stride = stride * Saturated::from(shape[idx]);
                if shape[idx - 1] == 1 {
                    continue;
                }
                let src = Saturated::from(strides[idx - 1]);
                if strict && (stride.0.is_none() || src.0.is_none()) {
                    return None;
                }
                if stride.0.is_some() && src.0.is_some() && stride != src {
                    return None;
                }
            }
        }
        Some(StridedLayout { strides: out, offset })
    }
}

impl MemrefLayout for Shaped<'_> {
    fn strides_and_offset(&self) -> Option<(Vec<i64>, i64)> {
        let layout = self.layout();
        let shape = self.shape.as_ref()?;
        if let Some(Attribute::Builtin { name, body: map, .. }) = layout
            && name == "affine_map"
        {
            return Linear::strides(map, shape.len());
        }
        let Some(layout) = layout else {
            let mut strides = alloc::vec![0i64; shape.len()];
            let mut running = 1i64;
            for (i, d) in shape.iter().enumerate().rev() {
                strides[i] = running;
                running = match (running, d) {
                    (Dim::DYNAMIC, _) | (_, Dim::Dynamic) => Dim::DYNAMIC,
                    (r, Dim::Static(n) | Dim::Scalable(n)) => r * n,
                };
            }
            return Some((strides, 0));
        };
        let StridedLayout { strides, offset } = StridedLayout::try_from(layout).ok()?;
        Some((strides, offset))
    }

    fn identity_layout(&self) -> bool {
        self.extras.iter().all(|a| match a {
            Attribute::Builtin { name, .. } if name == "strided" => StridedLayout::try_from(a).is_ok_and(|l| l.is_identity()),
            Attribute::Builtin { name, body, .. } if name == "affine_map" => {
                let Some((dims, results)) = body.trim_start_matches('<').trim_end_matches('>').split_once("->") else { return false };
                let squash = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
                let dims = squash(dims);
                !dims.contains('[') && dims == squash(results)
            }
            _ => true,
        })
    }

    fn contiguous_row_major(&self) -> bool {
        let dims = self.dims().unwrap_or_default();
        if self.shape.is_none() || dims.contains(&Dim::DYNAMIC) {
            return false;
        }
        let Some((strides, _)) = self.strides_and_offset() else { return false };
        let mut running = 1;
        let mut cur = dims.len() as i64 - 1;
        while cur >= 0 && strides[cur as usize] == running {
            running *= dims[cur as usize];
            cur -= 1;
        }
        while cur >= 0 && dims[cur as usize] == 1 {
            cur -= 1;
        }
        cur < 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Coef {
    K(i64),
    Dyn,
}

impl core::ops::Add for Coef {
    type Output = Coef;
    fn add(self, o: Coef) -> Coef {
        match (self, o) {
            (Coef::K(a), Coef::K(b)) => Coef::K(a + b),
            _ => Coef::Dyn,
        }
    }
}

impl core::ops::Mul for Coef {
    type Output = Coef;
    fn mul(self, o: Coef) -> Coef {
        match (self, o) {
            (Coef::K(0), _) | (_, Coef::K(0)) => Coef::K(0),
            (Coef::K(a), Coef::K(b)) => Coef::K(a * b),
            _ => Coef::Dyn,
        }
    }
}

impl From<Coef> for i64 {
    fn from(c: Coef) -> i64 {
        match c {
            Coef::K(k) => k,
            Coef::Dyn => Dim::DYNAMIC,
        }
    }
}

#[derive(Debug, Clone)]
struct Linear {
    dims: Vec<Coef>,
    off: Coef,
}

impl Linear {
    fn constant(rank: usize, c: Coef) -> Self {
        Self { dims: alloc::vec![Coef::K(0); rank], off: c }
    }

    fn is_constant(&self) -> bool {
        self.dims.iter().all(|d| *d == Coef::K(0))
    }

    fn add(mut self, o: Linear) -> Self {
        self.dims.iter_mut().zip(o.dims).for_each(|(a, b)| *a = *a + b);
        self.off = self.off + o.off;
        self
    }

    fn scale(mut self, c: Coef) -> Self {
        self.dims.iter_mut().for_each(|d| *d = *d * c);
        self.off = self.off * c;
        self
    }

    fn mul(self, o: Linear) -> Option<Self> {
        match (self.is_constant(), o.is_constant()) {
            (true, _) => Some(o.scale(self.off)),
            (_, true) => Some(self.scale(o.off)),
            _ => None,
        }
    }

    fn strides(map: &str, rank: usize) -> Option<(Vec<i64>, i64)> {
        let (_, results) = map.split_once("->")?;
        let results = results.trim().strip_suffix('>')?.trim();
        let expr = results.strip_prefix('(')?.strip_suffix(')')?;
        let tokens = Self::tokens(expr)?;
        let mut p = Parser { tokens: &tokens, at: 0, rank };
        let lin = p.sum()?;
        if p.at != tokens.len() {
            return None;
        }
        Some((lin.dims.into_iter().map(i64::from).collect(), lin.off.into()))
    }

    fn tokens(e: &str) -> Option<Vec<&str>> {
        let mut out = Vec::new();
        let mut rest = e.trim_start();
        while let Some(c) = rest.chars().next() {
            let n = if "+-*(),".contains(c) { 1 } else { rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len()) };
            if n == 0 {
                return None;
            }
            out.push(&rest[..n]);
            rest = rest[n..].trim_start();
        }
        Some(out)
    }
}

struct Parser<'t, 's> {
    tokens: &'t [&'s str],
    at: usize,
    rank: usize,
}

impl<'s> Parser<'_, 's> {
    fn peek(&self) -> Option<&'s str> {
        self.tokens.get(self.at).copied()
    }

    fn sum(&mut self) -> Option<Linear> {
        let mut acc = self.product()?;
        while let Some(op @ ("+" | "-")) = self.peek() {
            self.at += 1;
            let mut rhs = self.product()?;
            if op == "-" {
                rhs = rhs.scale(Coef::K(-1));
            }
            acc = acc.add(rhs);
        }
        Some(acc)
    }

    fn product(&mut self) -> Option<Linear> {
        let mut acc = self.atom()?;
        while self.peek() == Some("*") {
            self.at += 1;
            acc = acc.mul(self.atom()?)?;
        }
        Some(acc)
    }

    fn atom(&mut self) -> Option<Linear> {
        let t = self.peek()?;
        self.at += 1;
        if t == "(" {
            let e = self.sum()?;
            (self.peek() == Some(")")).then_some(())?;
            self.at += 1;
            return Some(e);
        }
        if t == "-" {
            return Some(self.atom()?.scale(Coef::K(-1)));
        }
        if let Some(i) = t.strip_prefix('d').and_then(|i| i.parse::<usize>().ok()) {
            let mut l = Linear::constant(self.rank, Coef::K(0));
            *l.dims.get_mut(i)? = Coef::K(1);
            return Some(l);
        }
        if t.strip_prefix('s').is_some_and(|i| i.parse::<usize>().is_ok()) {
            return Some(Linear::constant(self.rank, Coef::Dyn));
        }
        Some(Linear::constant(self.rank, Coef::K(t.parse().ok()?)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataLayout {
    pointers: BTreeMap<u32, (u64, u64)>,
    big_endian: bool,
}

impl DataLayout {
    pub fn closest<O: Registry>(body: &SSA<'_, O>, op: OpId) -> Self {
        let mut at = Some(op);
        while let Some(o) = at {
            if let Some(Attribute::Extended { ext, .. }) = discardable(body, o, "dlti.dl_spec") {
                return Self::of_spec(ext.body.as_deref().unwrap_or(""));
            }
            at = body.parent_op(o);
        }
        Self::default()
    }

    pub fn index_bitwidth<O: Registry>(body: &SSA<'_, O>, op: OpId) -> u32 {
        let mut at = Some(op);
        while let Some(o) = at {
            if let Some(bits) = discardable(body, o, "dlti.dl_spec").as_ref().and_then(Self::spec_index) {
                return bits;
            }
            at = body.parent_op(o);
        }
        64
    }

    fn spec_index(a: &Attribute<'_>) -> Option<u32> {
        let Attribute::Extended { ext, .. } = a else { return None };
        let body = ext.body.as_deref()?;
        let (_, rest) = body.split_once("dl_entry<index,").or_else(|| body.split_once("index ="))?;
        rest.trim_start().split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    }

    fn of_spec(spec: &str) -> Self {
        let mut dl = Self { big_endian: spec.contains(r#""dlti.endianness" = "big""#), ..Self::default() };
        for (_, rest) in spec.match_indices("!llvm.ptr").map(|(i, _)| ((), &spec[i + "!llvm.ptr".len()..])) {
            let (space, rest) = match rest.strip_prefix('<') {
                Some(r) => {
                    let end = r.find('>').unwrap_or(0);
                    (r[..end].trim().parse().unwrap_or(0), &r[end + 1..])
                }
                None => (0, rest),
            };
            let Some(values) = rest.trim_start().strip_prefix("= dense<") else { continue };
            let values = values.split('>').next().unwrap_or("").trim_matches(|c| c == '[' || c == ']');
            let bits: Vec<u64> = values.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            if let Some(&size) = bits.first() {
                dl.pointers.insert(space, (size, bits.get(1).copied().unwrap_or(size)));
            }
        }
        dl
    }

    pub fn big_endian(&self) -> bool {
        self.big_endian
    }

    pub fn size_in_bits(&self, ty: &Type<'_>) -> u64 {
        self.try_bits(ty).unwrap_or_else(|| Self::missing(ty))
    }

    pub fn size(&self, ty: &Type<'_>) -> u64 {
        self.size_in_bits(ty).div_ceil(8)
    }

    pub fn abi_align(&self, ty: &Type<'_>) -> u64 {
        self.try_abi_align(ty).unwrap_or_else(|| Self::missing(ty))
    }

    pub fn preferred_align(&self, ty: &Type<'_>) -> u64 {
        self.try_preferred_align(ty).unwrap_or_else(|| Self::missing(ty))
    }

    fn missing(ty: &Type<'_>) -> ! {
        panic!("neither the scoping op nor the type class provide data layout information for {ty}")
    }

    fn try_size(&self, ty: &Type<'_>) -> Option<u64> {
        Some(self.try_bits(ty)?.div_ceil(8))
    }

    fn try_bits(&self, ty: &Type<'_>) -> Option<u64> {
        Some(match ty {
            Type::Integer { width, .. } => u64::from(*width),
            Type::Float(_) => u64::from(ty.bit_width()?),
            Type::Index => 64,
            Type::Complex(et) => {
                let inner = self.try_bits(et)?;
                inner.next_multiple_of(self.try_preferred_align(et)? * 8) + inner
            }
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                let dims = s.dims()?;
                let (n, last) = (dims.iter().product::<i64>() as u64, *dims.last()? as u64);
                n / last * last.next_power_of_two() * self.try_size(&s.elem)? * 8
            }
            _ => match LlvmType::try_from(ty).ok()? {
                LlvmType::Ptr(space) => self.pointers.get(&space).map_or(64, |p| p.0),
                LlvmType::Array(n, et) => self.try_size(&et)?.next_multiple_of(self.try_abi_align(&et)?) * n * 8,
                LlvmType::Struct { packed, body: Some(body), .. } => {
                    let (mut size, mut align) = (0u64, 1);
                    for e in &body {
                        let a = if packed { 1 } else { self.try_abi_align(e)? };
                        size = size.next_multiple_of(a) + self.try_size(e)?;
                        align = align.max(a);
                    }
                    size.next_multiple_of(align) * 8
                }
                _ => return None,
            },
        })
    }

    fn try_abi_align(&self, ty: &Type<'_>) -> Option<u64> {
        Some(match ty {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => self.try_size(ty)?.next_power_of_two(),
            Type::Float(_) => self.try_size(ty)?.next_power_of_two(),
            Type::Index => self.try_abi_align(&Type::int(64))?,
            Type::Integer { width, .. } if *width < 64 => u64::from(width.div_ceil(8)).next_power_of_two(),
            Type::Integer { .. } => 4,
            Type::Complex(et) => self.try_abi_align(et)?,
            _ => match LlvmType::try_from(ty).ok()? {
                LlvmType::Ptr(space) => self.pointers.get(&space).map_or(8, |p| p.1 / 8),
                LlvmType::Array(_, et) => self.try_abi_align(&et)?,
                LlvmType::Struct { packed: true, body: Some(_), .. } => 1,
                LlvmType::Struct { body: Some(body), .. } => body.iter().try_fold(1, |a, e| Some(a.max(self.try_abi_align(e)?)))?,
                _ => return None,
            },
        })
    }

    fn try_preferred_align(&self, ty: &Type<'_>) -> Option<u64> {
        match ty {
            Type::Integer { .. } => Some(self.try_size(ty)?.next_power_of_two()),
            Type::Index => self.try_preferred_align(&Type::int(64)),
            Type::Complex(et) => self.try_preferred_align(et),
            _ => self.try_abi_align(ty),
        }
    }
}

impl<'a> MemrefReshape<'a> for Shaped<'a> {
    fn guaranteed_collapsible(&self, groups: &[Vec<i64>]) -> bool {
        self.identity_layout() || Reshaped::collapsed_layout(self, groups, true).is_some()
    }

    fn collapsed(&self, groups: &[Vec<i64>]) -> Option<Type<'a>> {
        let dims = self.dims()?;
        let shape: Vec<i64> = groups.iter().map(|g| g.iter().fold(Saturated::from(1), |acc, d| acc * Saturated::from(dims[*d as usize])).into()).collect();
        if self.identity_layout() {
            return Some(Reshaped::memref(self, &shape, None));
        }
        Some(Reshaped::memref(self, &shape, Some(Reshaped::collapsed_layout(self, groups, false)?)))
    }

    fn expanded(&self, shape: &[i64], groups: &[Vec<i64>]) -> Option<Type<'a>> {
        if self.identity_layout() {
            return Some(Reshaped::memref(self, shape, None));
        }
        let (strides, offset) = self.strides_and_offset()?;
        let mut reversed = Vec::with_capacity(shape.len());
        let mut at = shape.len();
        for (g, stride) in groups.iter().zip(&strides).rev() {
            let mut current = *stride;
            for _ in 0..g.len() {
                reversed.push(current);
                at -= 1;
                current = (Saturated::from(current) * Saturated::from(shape[at])).into();
            }
        }
        let mut out: Vec<i64> = reversed.into_iter().rev().collect();
        out.resize(shape.len(), 1);
        Some(Reshaped::memref(self, shape, Some(StridedLayout { strides: out, offset })))
    }
}

/// Whether a `memref.cast` from `src` to `dst` can be folded into its user: same element type and
/// rank, and `src` no less static than `dst` in shape, strides and offset (upstream
/// `memref::CastOp::canFoldIntoConsumerOp`; copied from the legacy patterns, which still use it)
pub fn memref_cast_foldable(src: &Type<'_>, dst: &Type<'_>) -> bool {
    let (Type::Shaped(s), Type::Shaped(d)) = (src, dst) else { return false };
    if s.kind != ShapedKind::MemRef || d.kind != s.kind || s.elem != d.elem {
        return false;
    }
    let (Some(ss), Some(ds)) = (&s.shape, &d.shape) else { return false };
    if ss.len() != ds.len() {
        return false;
    }
    let (Some((sst, so)), Some((dst_, doff))) = (s.strides_and_offset(), d.strides_and_offset()) else { return false };
    let more_static = |a: i64, b: i64| a == Dim::DYNAMIC && b != Dim::DYNAMIC;
    let dim = |x: &Dim| if let Dim::Static(n) = x { *n } else { Dim::DYNAMIC };
    !(ss.iter().zip(ds).any(|(a, b)| more_static(dim(a), dim(b))) || more_static(so, doff) || sst.iter().zip(&dst_).any(|(a, b)| more_static(*a, *b)))
}

// ---- broadcast shapes (upstream `OpTrait::util::getBroadcastedShape`, `staticallyKnownBroadcastable`) ----

/// Broadcasting of shapes
pub struct Broadcast;

impl Broadcast {
    pub fn shape(a: &[i64], b: &[i64]) -> Option<Vec<i64>> {
        let mut r = if a.len() > b.len() { a.to_vec() } else { b.to_vec() };
        let n = r.len();
        for (k, (x, y)) in a.iter().rev().zip(b.iter().rev()).enumerate() {
            let (x, y) = (*x, *y);
            r[n - 1 - k] = if x == Dim::DYNAMIC || y == Dim::DYNAMIC {
                if x > 1 {
                    x
                } else if y > 1 {
                    y
                } else if x == 1 {
                    y
                } else if y == 1 {
                    x
                } else {
                    Dim::DYNAMIC
                }
            } else if x == y || y == 1 {
                x
            } else if x == 1 {
                y
            } else {
                return None;
            };
        }
        Some(r)
    }

    pub fn known(shapes: &[Vec<i64>]) -> bool {
        let rank = shapes.iter().map(Vec::len).max().unwrap_or(0);
        for i in 0..rank {
            let mut dynamic = false;
            let mut non_one: Option<i64> = None;
            for e in shapes {
                let d = if i >= e.len() { 1 } else { e[e.len() - i - 1] };
                if d == 1 {
                    continue;
                }
                if d == Dim::DYNAMIC {
                    if dynamic || non_one.is_some() {
                        return false;
                    }
                    dynamic = true;
                }
                if non_one.is_some_and(|n| n != d) {
                    return false;
                }
                non_one = Some(d);
            }
        }
        true
    }
}

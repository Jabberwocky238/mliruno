//! The names text gives SSA values and blocks, mapped to the ids an IR gives them: both ways, as
//! an IR is read in (name to id) and written out (id to name).
//!
//! Reading, MLIR's scoping: each region opens a scope; a use looks the name up from the innermost scope out,
//! and may come before its definition within the region (across the blocks of a CFG), so a scope is
//! [`sealed`](NameTable::seal) once its region's names are all defined and before its uses are
//! looked up. A name `%x:2` defines a pack of two values, used as `%x#0` and `%x#1`.
//!
//! Writing, the IR names its values and blocks (numbering them, or as their ops ask) and the table
//! keeps each name: a number spelled once for all, or a string kept by the segment of its id.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Error, Str};

/// An id kept by segment: an IR splits its ids into segments that are built (and named) apart
pub trait Id: Copy {
    fn seg(self) -> u32;
    fn index(self) -> u32;
}

/// A `T` for each id `K`, by segment; an id never set reads as the fill
#[derive(Debug, Clone)]
pub struct IdVec<K, T> {
    base: u32,
    segs: Vec<Vec<T>>,
    fill: T,
    _k: core::marker::PhantomData<K>,
}

impl<K: Id, T: Clone + Default> Default for IdVec<K, T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<K, T> IdVec<K, T> {
    pub const fn new(fill: T) -> Self {
        Self { base: 0, segs: Vec::new(), fill, _k: core::marker::PhantomData }
    }
}

impl<K: Id, T: Clone> IdVec<K, T> {
    #[inline]
    pub fn get(&self, k: K) -> &T {
        self.segs.get(k.seg().wrapping_sub(self.base) as usize).and_then(|s| s.get(k.index() as usize)).unwrap_or(&self.fill)
    }

    pub fn get_mut(&mut self, k: K) -> &mut T {
        let fill = self.fill.clone();
        let (row, i) = (self.row(k.seg()), k.index() as usize);
        if row.len() <= i {
            row.resize(i + 1, fill);
        }
        &mut row[i]
    }

    fn row(&mut self, seg: u32) -> &mut Vec<T> {
        if self.segs.is_empty() {
            self.base = seg;
        } else if seg < self.base {
            self.segs.splice(0..0, (seg..self.base).map(|_| Vec::new()));
            self.base = seg;
        }
        let s = (seg - self.base) as usize;
        if self.segs.len() <= s {
            self.segs.resize_with(s + 1, Vec::new);
        }
        &mut self.segs[s]
    }

    pub fn push(&mut self, seg: u32, v: T) -> u32 {
        let row = self.row(seg);
        row.push(v);
        row.len() as u32 - 1
    }

    pub fn take_row(&mut self, seg: u32) -> Vec<T> {
        core::mem::take(self.row(seg))
    }

    pub fn put_row(&mut self, seg: u32, row: Vec<T>) {
        *self.row(seg) = row;
    }

    pub fn entries_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.segs.iter_mut().flatten()
    }

    #[inline]
    pub fn set(&mut self, k: K, v: T) {
        *self.get_mut(k) = v;
    }

    /// Each `T` mapped by `f`
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> IdVec<K, U> {
        IdVec { base: self.base, segs: self.segs.into_iter().map(|r| r.into_iter().map(&mut f).collect()).collect(), fill: f(self.fill), _k: core::marker::PhantomData }
    }

    /// Takes over every segment `other` has rows in
    pub fn absorb(&mut self, other: &mut Self) {
        let base = other.base;
        for (k, row) in other.segs.iter_mut().enumerate() {
            if !row.is_empty() {
                *self.row(base + k as u32) = core::mem::take(row);
            }
        }
    }
}

/// How a written name begins: a number (`%3`), or a string the table keeps (`%arg0`, `%c42`)
#[derive(Clone, Copy, Debug)]
pub enum Head {
    Num(u32),
    Str(u32),
}

/// A written value's name: its head, and its place in its pack (`%x#1`) when it has one
#[derive(Clone, Copy, Debug)]
pub struct Name {
    pub head: Head,
    pub index: Option<u32>,
}

/// Where a string head is kept: the segment of the id it names, its place there
#[derive(Debug, Clone, Copy)]
pub struct StrAt(pub u32, pub u32);

impl Id for StrAt {
    fn seg(self) -> u32 {
        self.0
    }

    fn index(self) -> u32 {
        self.1
    }
}

/// The names of one region
#[derive(Debug, Clone)]
struct Scope<'a, V, B> {
    /// A pack's name, where its values start in `ids`, how many there are; sorted once sealed
    values: Vec<(Str<'a>, u32, u32)>,
    ids: Vec<V>,
    labels: Vec<(Str<'a>, B)>,
    /// How many values the scope around had when this one opened: the names this one may not take
    cut: u32,
}

/// The names of an IR's values `V` and blocks `B`: read in, a stack of scopes from name to id;
/// written out, each id's name
#[derive(Debug, Clone)]
pub struct NameTable<'a, V, B> {
    scopes: Vec<Scope<'a, V, B>>,
    /// Written: each value's name
    names: IdVec<V, Option<Name>>,
    /// Written: each block's label: its number in its region (`^bb<n>`) or the name it was read with
    labels: IdVec<B, Option<Head>>,
    /// Written: the packs an op's results are named in, by their first result: where each starts
    packs: BTreeMap<V, Vec<u32>>,
    strs: IdVec<StrAt, Str<'a>>,
    nums: Vec<String>,
    bbs: Vec<String>,
}

impl<V, B> Default for NameTable<'_, V, B> {
    fn default() -> Self {
        Self {
            scopes: alloc::vec![Scope { values: Vec::new(), ids: Vec::new(), labels: Vec::new(), cut: 0 }],
            names: IdVec::new(None),
            labels: IdVec::new(None),
            packs: BTreeMap::new(),
            strs: IdVec::new(Str::Borrowed("")),
            nums: Vec::new(),
            bbs: Vec::new(),
        }
    }
}

impl<'a, V: Copy, B: Copy> NameTable<'a, V, B> {
    /// How many values the innermost scope holds: the `cut` of a region opened now
    pub fn mark(&self) -> u32 {
        self.top().ids.len() as u32
    }

    /// Opens a region's scope; `cut` is the [`mark`](Self::mark) of the scope around when the
    /// region's op was defined: an inner name may not shadow an outer one defined before
    pub fn push(&mut self, cut: u32) {
        self.scopes.push(Scope { values: Vec::new(), ids: Vec::new(), labels: Vec::new(), cut });
    }

    pub fn pop(&mut self) {
        self.scopes.pop();
    }

    /// Names the pack `ids` (an op's results, or one block argument) in the innermost scope
    pub fn define(&mut self, name: Str<'a>, ids: &[V]) {
        let s = self.top_mut();
        s.values.push((name, s.ids.len() as u32, ids.len() as u32));
        s.ids.extend_from_slice(ids);
    }

    /// Names a block of the innermost scope's region
    pub fn label(&mut self, name: Str<'a>, block: B) {
        self.top_mut().labels.push((name, block));
    }

    /// Ends the innermost scope's definitions: a name defined twice, or shadowing a visible outer
    /// one, is an error. Lookups in it come after.
    pub fn seal(&mut self) -> Result<(), Error> {
        self.seal_shadowing(0)
    }

    /// [`seal`](Self::seal), but the first `shadows` values defined in the scope (a region's entry
    /// arguments named after its op's operands, as `emitc.expression` reads) may shadow outer names
    pub fn seal_shadowing(&mut self, shadows: u32) -> Result<(), Error> {
        let (scope, outer) = self.scopes.split_last_mut().expect("a scope");
        sort(&mut scope.values, |v| &v.0).map_err(|n| format!("redefinition of SSA value '%{n}'"))?;
        sort(&mut scope.labels, |l| &l.0).map_err(|n| format!("redefinition of block '^{n}'"))?;
        let cuts = outer.iter().skip(1).map(|s| s.cut).chain([scope.cut]);
        let seen = |name: &str| outer.iter().zip(cuts.clone()).any(|(s, cut)| s.values.binary_search_by(|(k, ..)| (**k).cmp(name)).is_ok_and(|i| s.values[i].1 < cut));
        match scope.values.iter().find(|(n, at, _)| *at >= shadows && seen(n)) {
            Some((n, ..)) => Err(format!("redefinition of SSA value '%{n}'").into()),
            None => Ok(()),
        }
    }

    /// The value `%name#index` names, from the innermost sealed scope out
    pub fn value(&self, name: &str, index: Option<u32>) -> Result<V, Error> {
        let pack = self.scopes.iter().rev().find_map(|s| s.pack(name)).ok_or_else(|| format!("use of undefined value %{name}"))?;
        pack.get(index.unwrap_or(0) as usize).copied().ok_or_else(|| format!("%{name}#{} is out of range", index.unwrap_or(0)).into())
    }

    /// The block `name` labels in the innermost (sealed) scope: a successor is its region's
    pub fn block(&self, name: &str) -> Result<B, Error> {
        let s = self.top();
        s.labels.binary_search_by(|(k, _)| (**k).cmp(name)).map(|i| s.labels[i].1).map_err(|_| format!("reference to an undefined block ^{name}").into())
    }

    fn top(&self) -> &Scope<'a, V, B> {
        self.scopes.last().expect("a scope")
    }

    fn top_mut(&mut self) -> &mut Scope<'a, V, B> {
        self.scopes.last_mut().expect("a scope")
    }
}

/// Writing
impl<'a, V: Id + Ord, B: Id> NameTable<'a, V, B> {
    /// Names `v`
    pub fn name(&mut self, v: V, name: Option<Name>) {
        self.names.set(v, name);
    }

    pub fn is_named(&self, v: V) -> bool {
        self.names.get(v).is_some()
    }

    /// Numbers `b` in its region: it is written `^bb<n>`
    pub fn number(&mut self, b: B, n: u32) {
        self.labels.set(b, Some(Head::Num(n)));
    }

    /// Labels `b` as `head` says (a name it was read with: [`head`](Self::head))
    pub fn label_as(&mut self, b: B, head: Head) {
        self.labels.set(b, Some(head));
    }

    /// Takes `b`'s label away: it is written without one
    pub fn unlabel(&mut self, b: B) {
        self.labels.set(b, None);
    }

    /// Keeps the string head `s` of a name in segment `seg`
    pub fn head(&mut self, seg: u32, s: impl Into<Str<'a>>) -> Head {
        Head::Str(self.strs.push(seg, s.into()))
    }

    /// Names an op's results in packs starting at `starts`; `first` is its first result
    pub fn packs(&mut self, first: V, starts: Vec<u32>) {
        self.packs.insert(first, starts);
    }

    /// Where the packs of the op whose first result is `first` start (one pack unless set)
    pub fn packs_of(&self, first: V) -> &[u32] {
        self.packs.get(&first).map_or(&[0][..], |g| &g[..])
    }

    /// Moves the numbers of the names by `values`, and respells the `%arg<k>` heads at `args` from
    /// `arg`: a segment named apart, taking its place after the others
    pub fn shift(&mut self, values: u32, args: &[(StrAt, u32)], arg: u32) {
        for name in self.names.entries_mut().flatten() {
            if let Head::Num(i) = &mut name.head {
                *i += values;
            }
        }
        for (at, k) in args {
            *self.strs.get_mut(*at) = Str::Owned(format!("arg{}", k + arg));
        }
    }

    /// Takes over every segment of names `apart` wrote
    pub fn absorb(&mut self, apart: &mut Self) {
        self.names.absorb(&mut apart.names);
        self.labels.absorb(&mut apart.labels);
        self.strs.absorb(&mut apart.strs);
        self.packs.append(&mut apart.packs);
    }

    /// The name `v` was read with (a string head), and its place in its pack
    pub fn read_name(&self, v: V) -> Option<(Str<'a>, Option<u32>)> {
        match *self.names.get(v) {
            Some(Name { head: Head::Str(i), index }) => Some((self.strs.get(StrAt(v.seg(), i)).clone(), index)),
            _ => None,
        }
    }

    /// The label `b` was read with
    pub fn read_label(&self, b: B) -> Option<Str<'a>> {
        match *self.labels.get(b) {
            Some(Head::Str(i)) => Some(self.strs.get(StrAt(b.seg(), i)).clone()),
            _ => None,
        }
    }

    /// Takes the names `apart` wrote for segment `seg`
    pub fn take_seg(&mut self, seg: u32, apart: &mut Self) {
        self.names.put_row(seg, apart.names.take_row(seg));
        self.labels.put_row(seg, apart.labels.take_row(seg));
        self.strs.put_row(seg, apart.strs.take_row(seg));
        self.packs.append(&mut apart.packs);
    }

    /// Spells the numbers below `max` and the block labels below `bbs`, in parallel on `x`
    pub fn spell<X: moremath::Executor + Sync>(&mut self, max: u32, bbs: usize, x: &X) {
        let max = max as usize;
        let step = max.div_ceil(x.threads() * 4).max(1);
        let runs: Vec<_> = (0..max).step_by(step).map(|from| move || (from..(from + step).min(max)).map(|i| format!("{i}")).collect::<Vec<_>>()).collect();
        self.nums = x.execute(runs).into_iter().flatten().collect();
        self.bbs = (0..bbs).map(|i| format!("bb{i}")).collect();
    }

    fn spelled(&self, h: Head, seg: u32) -> &str {
        match h {
            Head::Num(i) => &self.nums[i as usize],
            Head::Str(i) => self.strs.get(StrAt(seg, i)),
        }
    }

    /// `v`'s name and its place in its pack, as it is written; `None` when it was not named
    pub fn spelling(&self, v: V) -> Option<(&str, Option<u32>)> {
        let Name { head, index } = (*self.names.get(v))?;
        Some((self.spelled(head, v.seg()), index))
    }

    /// `v` written with its sigil, `%x#1`
    pub fn print(&self, v: V) -> String {
        match self.spelling(v) {
            Some((name, Some(k))) => format!("%{name}#{k}"),
            Some((name, None)) => format!("%{name}"),
            None => String::from("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    /// Writes `v` with its sigil, `%x#1`
    pub fn write(&self, v: V, out: &mut dyn core::fmt::Write) -> core::fmt::Result {
        match self.spelling(v) {
            Some((name, Some(k))) => write!(out, "%{name}#{k}"),
            Some((name, None)) => write!(out, "%{name}"),
            None => out.write_str("%<<UNKNOWN SSA VALUE>>"),
        }
    }

    /// The label `b` is written with, without its sigil (`bb0`, or the name it was read with)
    pub fn label_of(&self, b: B) -> &str {
        match (*self.labels.get(b)).expect("a labeled block") {
            Head::Num(n) => &self.bbs[n as usize],
            head => self.spelled(head, b.seg()),
        }
    }

    /// Whether `b` has a label
    pub fn is_labeled(&self, b: B) -> bool {
        self.labels.get(b).is_some()
    }
}

impl<V, B> Scope<'_, V, B> {
    fn pack(&self, name: &str) -> Option<&[V]> {
        let i = self.values.binary_search_by(|(k, ..)| (**k).cmp(name)).ok()?;
        let (_, start, len) = self.values[i];
        Some(&self.ids[start as usize..(start + len) as usize])
    }
}

fn sort<'a, T>(xs: &mut [T], key: impl Fn(&T) -> &Str<'a>) -> Result<(), Str<'a>> {
    xs.sort_unstable_by(|a, b| key(a).cmp(key(b)));
    xs.windows(2).find(|w| key(&w[0]) == key(&w[1])).map_or(Ok(()), |w| Err(key(&w[0]).clone()))
}

impl<V, B> crate::IntoStatic for NameTable<'_, V, B> {
    type Static = NameTable<'static, V, B>;

    fn into_static(self) -> NameTable<'static, V, B> {
        NameTable {
            scopes: self
                .scopes
                .into_iter()
                .map(|s| Scope { values: s.values.into_iter().map(|(n, at, len)| (n.into_static(), at, len)).collect(), ids: s.ids, labels: s.labels.into_iter().map(|(n, b)| (n.into_static(), b)).collect(), cut: s.cut })
                .collect(),
            names: self.names,
            labels: self.labels,
            packs: self.packs,
            strs: self.strs.map(crate::IntoStatic::into_static),
            nums: self.nums,
            bbs: self.bbs,
        }
    }
}

//! 仿射表达式 [`AffineExpr`]、映射 [`AffineMap`]、整数集合 [`AffineSet`] 与步长布局 [`StridedLayout`]：
//! 化简规则同 MLIR，写法读入时直接建成化简过的表达式。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use mlircontext::{Attr, AttrData, AttrTrait, Context};

use crate::Shaped;

/// 仿射运算
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AffineBin {
    Add,
    Mul,
    Mod,
    FloorDiv,
    CeilDiv,
}

/// 仿射表达式
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AffineExpr {
    /// 第几个维度
    Dim(u32),
    /// 第几个符号
    Sym(u32),
    Const(i64),
    Bin(AffineBin, Box<AffineExpr>, Box<AffineExpr>),
}

use AffineExpr::{Const, Dim, Sym};

impl AffineBin {
    fn floor_div(a: i64, b: i64) -> i64 {
        let q = a / b;
        if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q }
    }

    fn ceil_div(a: i64, b: i64) -> i64 {
        let q = a / b;
        if (a % b != 0) && ((a < 0) == (b < 0)) { q + 1 } else { q }
    }

    fn modulo(a: i64, b: i64) -> i64 {
        let r = a % b;
        if r < 0 { r + b } else { r }
    }
}

impl AffineExpr {
    #[inline]
    pub fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 { a } else { Self::gcd(b, a % b) }
    }

    #[inline]
    fn raw(k: AffineBin, l: AffineExpr, r: AffineExpr) -> Self {
        AffineExpr::Bin(k, Box::new(l), Box::new(r))
    }

    #[inline]
    pub fn as_const(&self) -> Option<i64> {
        if let Const(c) = self { Some(*c) } else { None }
    }

    fn bin(&self) -> Option<(AffineBin, &AffineExpr, &AffineExpr)> {
        match self {
            AffineExpr::Bin(k, l, r) => Some((*k, l, r)),
            _ => None,
        }
    }

    #[inline]
    fn bin_of(&self, k: AffineBin) -> Option<(&AffineExpr, &AffineExpr)> {
        self.bin().filter(|b| b.0 == k).map(|b| (b.1, b.2))
    }

    fn is_symbolic_or_constant(&self) -> bool {
        match self {
            Const(_) | Sym(_) => true,
            Dim(_) => false,
            AffineExpr::Bin(_, l, r) => l.is_symbolic_or_constant() && r.is_symbolic_or_constant(),
        }
    }

    fn is_pure_affine(&self) -> bool {
        match self {
            Const(_) | Sym(_) | Dim(_) => true,
            AffineExpr::Bin(AffineBin::Add, l, r) => l.is_pure_affine() && r.is_pure_affine(),
            AffineExpr::Bin(AffineBin::Mul, l, r) => l.is_pure_affine() && r.is_pure_affine() && (l.as_const().is_some() || r.as_const().is_some()),
            AffineExpr::Bin(_, l, r) => l.is_pure_affine() && r.as_const().is_some(),
        }
    }

    pub fn largest_known_divisor(&self) -> i64 {
        match self {
            Dim(_) | Sym(_) => 1,
            Const(c) => c.abs(),
            AffineExpr::Bin(AffineBin::CeilDiv | AffineBin::FloorDiv, l, r) => match r.as_const() {
                Some(c) if c != 0 => {
                    let d = l.largest_known_divisor();
                    if d % c == 0 { (d / c).abs() } else { 1 }
                }
                _ => 1,
            },
            AffineExpr::Bin(AffineBin::Mul, l, r) => l.largest_known_divisor().wrapping_mul(r.largest_known_divisor()),
            AffineExpr::Bin(_, l, r) => AffineExpr::gcd(l.largest_known_divisor() as u64, r.largest_known_divisor() as u64) as i64,
        }
    }

    pub fn is_function_of_dim(&self, d: u32) -> bool {
        match self {
            Dim(x) => *x == d,
            AffineExpr::Bin(_, l, r) => l.is_function_of_dim(d) || r.is_function_of_dim(d),
            _ => false,
        }
    }

    pub fn binary(k: AffineBin, l: AffineExpr, r: AffineExpr) -> Self {
        match k {
            AffineBin::Add => l.add(r),
            AffineBin::Mul => l.mul(r),
            AffineBin::FloorDiv => l.floor_div(r),
            AffineBin::CeilDiv => l.ceil_div(r),
            AffineBin::Mod => l.modulo(r),
        }
    }

    fn order(a: AffineExpr, b: AffineExpr) -> (AffineExpr, AffineExpr) {
        match (&a, &b) {
            (Sym(x), Sym(y)) | (Dim(x), Dim(y)) => {
                if x < y {
                    (a, b)
                } else {
                    (b, a)
                }
            }
            (Sym(_), Dim(_)) => (b, a),
            _ => (a, b),
        }
    }

    pub fn add(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_add(&self, &o) {
            return s;
        }
        let (l, r) = Self::order(self, o);
        Self::raw(AffineBin::Add, l, r)
    }

    #[inline]
    pub fn add_const(self, v: i64) -> Self {
        self.add(Const(v))
    }

    fn simplify_add(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        let (lc, rc) = (lhs.as_const(), rhs.as_const());
        if let (Some(a), Some(b)) = (lc, rc) {
            return a.checked_add(b).map(Const);
        }
        if lc.is_some() || (lhs.is_symbolic_or_constant() && !rhs.is_symbolic_or_constant()) {
            return Some(rhs.clone().add(lhs.clone()));
        }
        if rc == Some(0) {
            return Some(lhs.clone());
        }
        let lbin = lhs.bin_of(AffineBin::Add);
        if let (Some((ll, lr)), Some(r)) = (lbin, rc)
            && let Some(lrc) = lr.as_const()
        {
            return Some(ll.clone().add_const(lrc + r));
        }
        let (c1, first) = match lhs.bin_of(AffineBin::Mul) {
            Some((l, r)) if r.as_const().is_some() => (r.as_const().expect("const"), l),
            _ => (1, lhs),
        };
        let rmul = rhs.bin_of(AffineBin::Mul);
        let (c2, second) = match rmul {
            Some((l, r)) if r.as_const().is_some() => (r.as_const().expect("const"), l),
            _ => (1, rhs),
        };
        if first == second {
            return Some(AffineExpr::binary(AffineBin::Mul, first.clone(), Const(c1 + c2)));
        }
        if let Some((ll, lr)) = lbin
            && let Some(lrc) = lr.as_const()
        {
            return Some(ll.clone().add(rhs.clone()).add(Const(lrc)));
        }
        let (_, rl, rr) = rhs.bin()?;
        if rr.as_const() == Some(-1)
            && let Some((lrl, lrr)) = rl.bin_of(AffineBin::Mul)
        {
            let (fl, fr) = lrl.bin_of(AffineBin::FloorDiv)?;
            if fr == lrr && lhs == fl {
                return Some(lhs.clone().modulo(lrr.clone()));
            }
        }
        let (llrhs, rlrhs) = rl.bin_of(AffineBin::FloorDiv)?;
        if !matches!(rhs.bin(), Some((AffineBin::Mul, ..))) {
            return None;
        }
        let positive = rlrhs.as_const().is_some_and(|c| c > 0);
        if positive && lhs == llrhs && *rlrhs == rr.clone().neg() {
            return Some(lhs.clone().modulo(rlrhs.clone()));
        }
        if let Some((ll, lr)) = lbin
            && let Some(s) = Self::simplify_add(lr, rhs)
        {
            return Some(ll.clone().add(s));
        }
        None
    }

    pub fn mul(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_mul(&self, &o) {
            return s;
        }
        let (l, r) = Self::order(self, o);
        Self::raw(AffineBin::Mul, l, r)
    }

    #[inline]
    pub fn mul_const(self, v: i64) -> Self {
        self.mul(Const(v))
    }

    fn simplify_mul(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        let (lc, rc) = (lhs.as_const(), rhs.as_const());
        if let (Some(a), Some(b)) = (lc, rc) {
            return a.checked_mul(b).map(Const);
        }
        if !lhs.is_symbolic_or_constant() && !rhs.is_symbolic_or_constant() {
            return None;
        }
        if !rhs.is_symbolic_or_constant() || lc.is_some() {
            return Some(rhs.clone().mul(lhs.clone()));
        }
        match rc {
            Some(1) => return Some(lhs.clone()),
            Some(0) => return Some(Const(0)),
            _ => {}
        }
        if let Some((ll, lr)) = lhs.bin_of(AffineBin::Mul)
            && let Some(lrc) = lr.as_const()
        {
            if let Some(r) = rc {
                return Some(ll.clone().mul_const(lrc * r));
            }
            return Some(ll.clone().mul(rhs.clone()).mul(Const(lrc)));
        }
        None
    }

    #[inline]
    pub fn neg(self) -> Self {
        self.mul(Const(-1))
    }

    #[inline]
    pub fn sub(self, o: AffineExpr) -> Self {
        self.add(o.neg())
    }

    pub fn floor_div(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_floor_div(&self, &o) {
            return s;
        }
        Self::raw(AffineBin::FloorDiv, self, o)
    }

    fn simplify_floor_div(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        if let Some(s) = Self::simplify_div(lhs, rhs, AffineBin::floor_div) {
            return Some(s);
        }
        let r = rhs.as_const().filter(|c| *c != 0)?;
        let (ll, lr) = lhs.bin_of(AffineBin::Add)?;
        (ll.largest_known_divisor() % r == 0 || lr.largest_known_divisor() % r == 0).then(|| ll.clone().floor_div(Const(r)).add(lr.clone().floor_div(Const(r))))
    }

    /// 两种取整共有的化简；常数相除按 `div` 取整
    fn simplify_div(lhs: &AffineExpr, rhs: &AffineExpr, div: impl Fn(i64, i64) -> i64) -> Option<AffineExpr> {
        // 除数为正（或是符号）时
        if lhs == rhs && rhs.as_const().is_none_or(|c| c >= 1) {
            return Some(Const(1));
        }
        let r = rhs.as_const().filter(|c| *c != 0)?;
        if let Some(l) = lhs.as_const() {
            if l == i64::MIN && r == -1 {
                return None;
            }
            return Some(Const(div(l, r)));
        }
        if r == 1 {
            return Some(lhs.clone());
        }
        if let Some((ll, lr)) = lhs.bin_of(AffineBin::Mul)
            && let Some(lrc) = lr.as_const()
            && lrc % r == 0
        {
            return Some(ll.clone().mul_const(lrc / r));
        }
        None
    }

    pub fn ceil_div(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_div(&self, &o, AffineBin::ceil_div) {
            return s;
        }
        Self::raw(AffineBin::CeilDiv, self, o)
    }

    pub fn modulo(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_mod(&self, &o) {
            return s;
        }
        Self::raw(AffineBin::Mod, self, o)
    }

    fn simplify_mod(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        // 除数为正（或是符号）时
        if lhs == rhs && rhs.as_const().is_none_or(|c| c >= 1) {
            return Some(Const(0));
        }
        let r = rhs.as_const().filter(|c| *c >= 1)?;
        if let Some(l) = lhs.as_const() {
            return Some(Const(AffineBin::modulo(l, r)));
        }
        if lhs.largest_known_divisor() % r == 0 {
            return Some(Const(0));
        }
        if let Some((ll, lr)) = lhs.bin_of(AffineBin::Add) {
            if ll.largest_known_divisor() % r == 0 {
                return Some(lr.clone().modulo(Const(r)));
            }
            if lr.largest_known_divisor() % r == 0 {
                return Some(ll.clone().modulo(Const(r)));
            }
        }
        if let Some((ll, lr)) = lhs.bin_of(AffineBin::Mod)
            && let Some(i) = lr.as_const()
            && i >= 1
            && AffineBin::modulo(i, r) == 0
        {
            return Some(ll.clone().modulo(Const(r)));
        }
        None
    }

    pub fn replace(&self, dims: &[AffineExpr], syms: &[AffineExpr]) -> AffineExpr {
        match self {
            Const(_) => self.clone(),
            Dim(d) => dims.get(*d as usize).cloned().unwrap_or_else(|| self.clone()),
            Sym(s) => syms.get(*s as usize).cloned().unwrap_or_else(|| self.clone()),
            AffineExpr::Bin(k, l, r) => {
                let (nl, nr) = (l.replace(dims, syms), r.replace(dims, syms));
                if nl == **l && nr == **r {
                    return self.clone();
                }
                AffineExpr::binary(*k, nl, nr)
            }
        }
    }

    pub fn walk(&self, f: &mut impl FnMut(&AffineExpr)) {
        if let AffineExpr::Bin(_, l, r) = self {
            l.walk(f);
            r.walk(f);
        }
        f(self);
    }

    fn from_flat(flat: &[i64], dims: u32, syms: u32, locals: &[AffineExpr]) -> AffineExpr {
        let mut e = Const(0);
        for j in 0..(dims + syms) as usize {
            if flat[j] == 0 {
                continue;
            }
            let id = if (j as u32) < dims { Dim(j as u32) } else { Sym(j as u32 - dims) };
            e = e.add(id.mul_const(flat[j]));
        }
        for j in (dims + syms) as usize..flat.len() - 1 {
            if flat[j] == 0 {
                continue;
            }
            e = e.add(locals[j - (dims + syms) as usize].clone().mul_const(flat[j]));
        }
        let c = *flat.last().expect("constant column");
        if c != 0 {
            e = e.add_const(c);
        }
        e
    }

    fn from_flat_semi(flat: &[i64], dims: u32, syms: u32, locals: &[AffineExpr]) -> AffineExpr {
        let base = (dims + syms) as usize;
        let mut entries: Vec<((u32, i64), i64, AffineExpr)> = Vec::new();
        let mut offset_sym: i64 = 0;
        let mut offset_dim: i64 = -1;
        let top = i64::from(dims.max(syms));
        for j in dims as usize..base {
            if flat[j] == 0 {
                continue;
            }
            entries.push(((j as u32 - dims, top + offset_sym), flat[j], Sym(j as u32 - dims)));
            offset_sym += 1;
        }
        let mut added = vec![false; flat.len() - base - 1];
        for (i, e) in locals.iter().enumerate() {
            if flat[base + i] == 0 {
                continue;
            }
            let Some((_, lhs, rhs)) = e.bin() else { continue };
            let simple = |x: &AffineExpr| matches!(x, Dim(_) | Sym(_));
            if !(simple(lhs) && (simple(rhs) || rhs.as_const().is_some())) {
                continue;
            }
            let key = match (lhs, rhs) {
                (Dim(p), Const(_)) => {
                    let k = (*p, offset_dim);
                    offset_dim -= 1;
                    k
                }
                (Sym(p), Const(_)) | (Sym(p), Sym(_)) => {
                    let k = (*p, top + offset_sym);
                    offset_sym += 1;
                    k
                }
                (Dim(p), Sym(q)) => (*p, i64::from(*q)),
                _ => continue,
            };
            entries.push((key, flat[base + i], e.clone()));
            added[i] = true;
        }
        for j in 0..dims as usize {
            if flat[j] == 0 {
                continue;
            }
            entries.push(((j as u32, offset_dim), flat[j], Dim(j as u32)));
            offset_dim -= 1;
        }
        entries.sort_by(|a, b| a.0.0.cmp(&b.0.0).then((a.0.1 as i32 as u32).cmp(&(b.0.1 as i32 as u32))));
        let mut e = Const(0);
        for (_, c, x) in entries {
            e = e.add(x.mul_const(c));
        }
        for j in base..flat.len() - 1 {
            if flat[j] == 0 || added[j - base] {
                continue;
            }
            e = e.add(locals[j - base].clone().mul_const(flat[j]));
        }
        let c = *flat.last().expect("constant column");
        if c != 0 {
            e = e.add_const(c);
        }
        e
    }

    pub fn flatten(&self, dims: u32, syms: u32) -> Option<(Vec<i64>, usize)> {
        let mut fl = Flattener::new(dims, syms);
        fl.walk(self)?;
        let n = fl.locals.len();
        Some((fl.stack.pop()?, n))
    }

    pub fn simplify(&self, dims: u32, syms: u32) -> AffineExpr {
        let expr = if self.is_pure_affine() { self.clone() } else { self.simplify_semi(dims, syms) };
        let mut fl = Flattener::new(dims, syms);
        if fl.walk(&expr).is_none() {
            return expr;
        }
        let flat = fl.stack.pop().expect("one result");
        if !expr.is_pure_affine() && expr == Self::from_flat(&flat, dims, syms, &fl.locals) {
            return expr;
        }
        if expr.is_pure_affine() { Self::from_flat(&flat, dims, syms, &fl.locals) } else { Self::from_flat_semi(&flat, dims, syms, &fl.locals) }
    }

    fn summands(&self, out: &mut Vec<AffineExpr>) {
        match self.bin_of(AffineBin::Add) {
            Some((l, r)) => {
                l.summands(out);
                r.summands(out);
            }
            None => out.push(self.clone()),
        }
    }

    fn negated(&self) -> Option<&AffineExpr> {
        let (l, r) = self.bin_of(AffineBin::Mul)?;
        if l.as_const() == Some(-1) {
            return Some(r);
        }
        (r.as_const() == Some(-1)).then_some(l)
    }

    fn mod_of_mod_subtraction(lhs: &AffineExpr, rhs: &AffineExpr, dims: u32, syms: u32) -> bool {
        let mut s = Vec::new();
        lhs.summands(&mut s);
        for i in 0..s.len() {
            let Some(inner) = s[i].negated() else { continue };
            let Some((ml, mr)) = inner.bin_of(AffineBin::Mod) else { continue };
            if mr != rhs {
                continue;
            }
            let mut diff = Const(0);
            for (j, x) in s.iter().enumerate() {
                if i != j {
                    diff = diff.add(x.clone());
                }
            }
            diff = diff.sub(ml.clone()).simplify(dims, syms);
            if diff == Const(0) {
                return true;
            }
        }
        false
    }

    fn can_divide_by_symbol(&self, pos: u32, op: AffineBin, from_mul: bool) -> bool {
        match self {
            Const(c) => *c == 0,
            Dim(_) => false,
            Sym(s) => *s == pos,
            AffineExpr::Bin(AffineBin::Add, l, r) => l.can_divide_by_symbol(pos, op, false) && r.can_divide_by_symbol(pos, op, false),
            AffineExpr::Bin(AffineBin::Mod, l, r) => l.can_divide_by_symbol(pos, AffineBin::Mod, false) && r.can_divide_by_symbol(pos, AffineBin::Mod, false),
            AffineExpr::Bin(AffineBin::Mul, l, r) => l.can_divide_by_symbol(pos, op, true) || r.can_divide_by_symbol(pos, op, true),
            AffineExpr::Bin(k, l, _) => *k == op && !from_mul && l.can_divide_by_symbol(pos, *k, false),
        }
    }

    fn symbolic_divide(&self, pos: u32, op: AffineBin) -> Option<AffineExpr> {
        Some(match self {
            Const(c) => {
                if *c != 0 {
                    return None;
                }
                Const(0)
            }
            Dim(_) => return None,
            Sym(_) => Const(1),
            AffineExpr::Bin(AffineBin::Add, l, r) => AffineExpr::binary(AffineBin::Add, l.symbolic_divide(pos, op)?, r.symbolic_divide(pos, op)?),
            AffineExpr::Bin(AffineBin::Mod, l, r) => AffineExpr::binary(AffineBin::Mod, l.symbolic_divide(pos, AffineBin::Mod)?, r.symbolic_divide(pos, AffineBin::Mod)?),
            AffineExpr::Bin(AffineBin::Mul, l, r) => {
                if !l.can_divide_by_symbol(pos, op, false) {
                    (**l).clone().mul(r.symbolic_divide(pos, op)?)
                } else {
                    l.symbolic_divide(pos, op)?.mul((**r).clone())
                }
            }
            AffineExpr::Bin(k, l, r) => AffineExpr::binary(*k, l.symbolic_divide(pos, *k)?, (**r).clone()),
        })
    }

    fn simplify_semi(&self, dims: u32, syms: u32) -> AffineExpr {
        match self {
            Const(_) | Dim(_) | Sym(_) => self.clone(),
            AffineExpr::Bin(k @ (AffineBin::Add | AffineBin::Mul), l, r) => AffineExpr::binary(*k, l.simplify_semi(dims, syms), r.simplify_semi(dims, syms)),
            AffineExpr::Bin(k, l, r) => {
                let (sl, sr) = (l.simplify_semi(dims, syms), r.simplify_semi(dims, syms));
                if Self::mod_of_mod_subtraction(&sl, &sr, dims, syms) {
                    return Const(0);
                }
                let Sym(pos) = sr else { return AffineExpr::binary(*k, sl, sr) };
                if !l.can_divide_by_symbol(pos, *k, false) {
                    return AffineExpr::binary(*k, sl, sr);
                }
                if *k == AffineBin::Mod {
                    return Const(0);
                }
                sl.symbolic_divide(pos, *k).unwrap_or_else(|| AffineExpr::binary(*k, sl, sr))
            }
        }
    }
}

struct Flattener {
    dims: u32,
    syms: u32,
    stack: Vec<Vec<i64>>,
    locals: Vec<AffineExpr>,
}

impl Flattener {
    #[inline]
    fn new(dims: u32, syms: u32) -> Self {
        Self { dims, syms, stack: Vec::new(), locals: Vec::new() }
    }

    #[inline]
    fn cols(&self) -> usize {
        (self.dims + self.syms) as usize + self.locals.len() + 1
    }

    #[inline]
    fn local_start(&self) -> usize {
        (self.dims + self.syms) as usize
    }

    fn walk(&mut self, e: &AffineExpr) -> Option<()> {
        if let AffineExpr::Bin(_, l, r) = e {
            self.walk(l)?;
            self.walk(r)?;
        }
        self.visit(e)
    }

    #[inline]
    fn row(&self) -> Vec<i64> {
        vec![0; self.cols()]
    }

    #[inline]
    fn find_local(&self, e: &AffineExpr) -> Option<usize> {
        self.locals.iter().position(|l| l == e)
    }

    fn add_local(&mut self, e: AffineExpr) {
        let at = self.local_start() + self.locals.len();
        for r in &mut self.stack {
            r.insert(at, 0);
        }
        self.locals.push(e);
    }

    fn semi_affine_local(&mut self, e: AffineExpr) {
        let loc = self.find_local(&e);
        if loc.is_none() {
            self.add_local(e);
        }
        let n = self.locals.len();
        let start = self.local_start();
        let lhs = self.stack.last_mut().expect("lhs");
        lhs.iter_mut().for_each(|x| *x = 0);
        lhs[start + loc.unwrap_or(n - 1)] = 1;
    }

    #[inline]
    fn expr(&self, row: &[i64]) -> AffineExpr {
        AffineExpr::from_flat(row, self.dims, self.syms, &self.locals)
    }

    fn visit(&mut self, e: &AffineExpr) -> Option<()> {
        match e {
            Dim(d) => {
                let mut r = self.row();
                r[*d as usize] = 1;
                self.stack.push(r);
            }
            Sym(s) => {
                let mut r = self.row();
                r[(self.dims + s) as usize] = 1;
                self.stack.push(r);
            }
            Const(c) => {
                let mut r = self.row();
                *r.last_mut().expect("constant") = *c;
                self.stack.push(r);
            }
            AffineExpr::Bin(AffineBin::Add, ..) => {
                let rhs = self.stack.pop()?;
                let lhs = self.stack.last_mut()?;
                lhs.iter_mut().zip(rhs).for_each(|(a, b)| *a += b);
            }
            AffineExpr::Bin(AffineBin::Mul, _, r) => {
                let rhs = self.stack.pop()?;
                if r.as_const().is_none() {
                    let lhs = self.stack.last()?.clone();
                    let prod = self.expr(&lhs).mul(self.expr(&rhs));
                    self.semi_affine_local(prod);
                    return Some(());
                }
                let c = *rhs.last()?;
                self.stack.last_mut()?.iter_mut().for_each(|x| *x *= c);
            }
            AffineExpr::Bin(AffineBin::Mod, _, r) => {
                let rhs = self.stack.pop()?;
                if r.as_const().is_none() {
                    let lhs = self.stack.last()?.clone();
                    let m = self.expr(&lhs).modulo(self.expr(&rhs));
                    self.semi_affine_local(m);
                    return Some(());
                }
                let c = *rhs.last()?;
                if c <= 0 {
                    return None;
                }
                let lhs = self.stack.last()?.clone();
                if lhs.iter().all(|x| x % c == 0) {
                    self.stack.last_mut()?.iter_mut().for_each(|x| *x = 0);
                    return Some(());
                }
                let mut g = c as u64;
                for x in &lhs {
                    g = AffineExpr::gcd(g, x.unsigned_abs());
                }
                let dividend: Vec<i64> = lhs.iter().map(|x| x / g as i64).collect();
                let divisor = c / g as i64;
                let fd = self.expr(&dividend).floor_div(Const(divisor));
                match self.find_local(&fd) {
                    None => {
                        self.add_local(fd);
                        let at = self.local_start() + self.locals.len() - 1;
                        self.stack.last_mut()?[at] = -c;
                    }
                    Some(l) => {
                        let at = self.local_start() + l;
                        self.stack.last_mut()?[at] -= c;
                    }
                }
            }
            AffineExpr::Bin(k @ (AffineBin::FloorDiv | AffineBin::CeilDiv), _, r) => {
                let ceil = *k == AffineBin::CeilDiv;
                let rhs = self.stack.pop()?;
                if r.as_const().is_none() {
                    let lhs = self.stack.last()?.clone();
                    let (a, b) = (self.expr(&lhs), self.expr(&rhs));
                    let d = if ceil { a.ceil_div(b) } else { a.floor_div(b) };
                    self.semi_affine_local(d);
                    return Some(());
                }
                let c = *rhs.last()?;
                if c <= 0 {
                    return None;
                }
                let mut g = c.unsigned_abs();
                for x in self.stack.last()?.iter() {
                    g = AffineExpr::gcd(g, x.unsigned_abs());
                }
                if g != 1 {
                    self.stack.last_mut()?.iter_mut().for_each(|x| *x /= g as i64);
                }
                let divisor = c / g as i64;
                if divisor == 1 {
                    return Some(());
                }
                let lhs = self.stack.last()?.clone();
                let a = self.expr(&lhs);
                let d = if ceil { a.ceil_div(Const(divisor)) } else { a.floor_div(Const(divisor)) };
                let loc = self.find_local(&d);
                if loc.is_none() {
                    self.add_local(d);
                }
                let n = self.locals.len();
                let start = self.local_start();
                let lhs = self.stack.last_mut()?;
                lhs.iter_mut().for_each(|x| *x = 0);
                lhs[start + loc.unwrap_or(n - 1)] = 1;
            }
        }
        Some(())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Strength {
    Weak,
    Strong,
}

impl AffineExpr {
    fn print(&self, f: &mut String, s: Strength, n: &Names<'_>) {
        let (k, l, r) = match self {
            Sym(p) => return f.push_str(&n.syms.get(*p as usize).cloned().unwrap_or_else(|| format!("s{p}"))),
            Dim(p) => return f.push_str(&n.dims.get(*p as usize).cloned().unwrap_or_else(|| format!("d{p}"))),
            Const(c) => return f.push_str(&format!("{c}")),
            AffineExpr::Bin(k, l, r) => (*k, &**l, &**r),
        };
        let open = |f: &mut String| {
            if s == Strength::Strong {
                f.push('(');
            }
        };
        let close = |f: &mut String| {
            if s == Strength::Strong {
                f.push(')');
            }
        };
        if k != AffineBin::Add {
            open(f);
            if k == AffineBin::Mul && r.as_const() == Some(-1) {
                f.push('-');
                l.print(f, Strength::Strong, n);
                return close(f);
            }
            l.print(f, Strength::Strong, n);
            f.push_str(match k {
                AffineBin::Mul => " * ",
                AffineBin::FloorDiv => " floordiv ",
                AffineBin::CeilDiv => " ceildiv ",
                _ => " mod ",
            });
            r.print(f, Strength::Strong, n);
            return close(f);
        }
        open(f);
        if let Some((rl, rr)) = r.bin_of(AffineBin::Mul)
            && let Some(c) = rr.as_const()
        {
            if c == -1 {
                l.print(f, Strength::Weak, n);
                f.push_str(" - ");
                rl.print(f, if matches!(rl, AffineExpr::Bin(AffineBin::Add, ..)) { Strength::Strong } else { Strength::Weak }, n);
                return close(f);
            }
            if c < -1 {
                l.print(f, Strength::Weak, n);
                f.push_str(" - ");
                rl.print(f, Strength::Strong, n);
                f.push_str(&format!(" * {}", -c));
                return close(f);
            }
        }
        if let Some(c) = r.as_const()
            && c < 0
        {
            l.print(f, Strength::Weak, n);
            f.push_str(&format!(" - {}", -(c as i128)));
            return close(f);
        }
        l.print(f, Strength::Weak, n);
        f.push_str(" + ");
        r.print(f, Strength::Weak, n);
        close(f)
    }
}

/// 维度与符号写成什么（没给的写 `d{i}` / `s{i}`）
#[derive(Default)]
struct Names<'n> {
    dims: &'n [String],
    syms: &'n [String],
}

impl AffineExpr {
    /// 第 `i` 个维度写成 `dims[i]`、第 `j` 个符号写成 `syms[j]` 的写法（affine op 的下标里直接写操作数）
    pub(crate) fn show_with(&self, dims: &[String], syms: &[String]) -> String {
        let mut s = String::new();
        self.print(&mut s, Strength::Weak, &Names { dims, syms });
        s
    }
}

impl fmt::Display for AffineExpr {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        self.print(&mut s, Strength::Weak, &Names::default());
        f.write_str(&s)
    }
}

/// 仿射映射 `(d0)[s0] -> (d0 + s0)`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AffineMap {
    pub dims: u32,
    pub syms: u32,
    pub results: Vec<AffineExpr>,
}

impl AffineMap {
    /// `(d0, d1)[s0]`
    fn write_header(f: &mut fmt::Formatter<'_>, dims: u32, syms: u32) -> fmt::Result {
        let names = |c: char, n: u32| (0..n).map(|i| format!("{c}{i}")).collect::<Vec<_>>().join(", ");
        write!(f, "({})", names('d', dims))?;
        if syms != 0 {
            write!(f, "[{}]", names('s', syms))?;
        }
        Ok(())
    }
}

impl fmt::Display for AffineMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        AffineMap::write_header(f, self.dims, self.syms)?;
        let results: Vec<String> = self.results.iter().map(|r| format!("{r}")).collect();
        write!(f, " -> ({})", results.join(", "))
    }
}

/// 整数集合 `(d0) : (d0 - 1 >= 0)`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffineSet {
    pub dims: u32,
    pub syms: u32,
    /// 约束：表达式，以及是 `== 0`（否则是 `>= 0`）
    pub constraints: Vec<(AffineExpr, bool)>,
}

impl fmt::Display for AffineSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        AffineMap::write_header(f, self.dims, self.syms)?;
        let cs: Vec<String> = self.constraints.iter().map(|(e, eq)| format!("{e} {}", if *eq { "== 0" } else { ">= 0" })).collect();
        // 同 MLIR：没有约束写成恒真的一条
        if cs.is_empty() {
            return f.write_str(" : (0 == 0)");
        }
        write!(f, " : ({})", cs.join(", "))
    }
}

impl AffineMap {
    #[inline]
    pub fn replace_expr(&self, from: &AffineExpr, to: &AffineExpr, nd: u32, ns: u32) -> Self {
        Self { dims: nd, syms: ns, results: self.results.iter().map(|r| r.replace_sub(from, to)).collect() }
    }

    #[inline]
    pub fn shifted(&self, nd: u32, ns: u32) -> Self {
        let dims: Vec<AffineExpr> = (0..self.dims).map(|d| AffineExpr::Dim(d + nd)).collect();
        let syms: Vec<AffineExpr> = (0..self.syms).map(|s| AffineExpr::Sym(s + ns)).collect();
        self.replace(&dims, &syms, self.dims + nd, self.syms + ns)
    }

    pub fn constant_fold(&self, consts: &[Option<i64>]) -> Result<Option<Vec<i64>>, ()> {
        let mut out = Vec::new();
        for r in &self.results {
            match r.const_eval(self.dims, consts)? {
                Some(v) => out.push(v),
                None => return Ok(None),
            }
        }
        Ok(Some(out))
    }
}

impl AffineExpr {
    fn replace_sub(&self, from: &AffineExpr, to: &AffineExpr) -> AffineExpr {
        if self == from {
            return to.clone();
        }
        match self {
            AffineExpr::Bin(k, l, r) => {
                let (nl, nr) = (l.replace_sub(from, to), r.replace_sub(from, to));
                if nl == **l && nr == **r {
                    return self.clone();
                }
                AffineExpr::binary(*k, nl, nr)
            }
            _ => self.clone(),
        }
    }

    pub fn const_eval(&self, dims: u32, consts: &[Option<i64>]) -> Result<Option<i64>, ()> {
        Ok(match self {
            AffineExpr::Const(c) => Some(*c),
            AffineExpr::Dim(d) => consts.get(*d as usize).copied().flatten(),
            AffineExpr::Sym(s) => consts.get((dims + s) as usize).copied().flatten(),
            AffineExpr::Bin(k, l, r) => {
                let (Some(a), Some(b)) = (l.const_eval(dims, consts)?, r.const_eval(dims, consts)?) else { return Ok(None) };
                match k {
                    AffineBin::Add => Some(a.wrapping_add(b)),
                    AffineBin::Mul => Some(a.wrapping_mul(b)),
                    AffineBin::Mod => {
                        if b < 1 {
                            return Err(());
                        }
                        Some(a.rem_euclid(b))
                    }
                    AffineBin::FloorDiv | AffineBin::CeilDiv => {
                        if b == 0 {
                            return Err(());
                        }
                        let q = a / b;
                        let exact = a % b == 0;
                        Some(match k {
                            AffineBin::FloorDiv if !exact && ((a < 0) != (b < 0)) => q - 1,
                            AffineBin::CeilDiv if !exact && ((a < 0) == (b < 0)) => q + 1,
                            _ => q,
                        })
                    }
                }
            }
        })
    }
}

impl AffineExpr {
    pub fn replace_all(&self, map: &[(AffineExpr, AffineExpr)]) -> AffineExpr {
        if let Some((_, to)) = map.iter().find(|(f, _)| f == self) {
            return to.clone();
        }
        match self {
            AffineExpr::Bin(k, l, r) => {
                let (nl, nr) = (l.replace_all(map), r.replace_all(map));
                if nl == **l && nr == **r {
                    return self.clone();
                }
                AffineExpr::binary(*k, nl, nr)
            }
            _ => self.clone(),
        }
    }
}

/// 读到的表达式，与它按写法是不是只由符号与常量组成（乘法、除法的限制按写法查，不按化简之后的）
type Parsed = (AffineExpr, bool);

/// 仿射映射与集合的写法的读入；读不出一律为 `None`
struct Cur<'a> {
    rest: &'a str,
    dims: Vec<&'a str>,
    syms: Vec<&'a str>,
}

impl<'a> Cur<'a> {
    /// 从 `(d0, d1)[s0]` 读起；尖括号可有可无。名字重复读不出
    fn new(text: &'a str) -> Option<Self> {
        let t = text.trim();
        let rest = t.strip_prefix('<').and_then(|x| x.strip_suffix('>')).unwrap_or(t);
        let mut c = Self { rest, dims: Vec::new(), syms: Vec::new() };
        c.expect("(")?;
        c.dims = c.list(")", Self::name)?;
        if c.eat("[") {
            c.syms = c.list("]", Self::name)?;
        }
        let all: Vec<&str> = c.dims.iter().chain(&c.syms).copied().collect();
        (!all.iter().enumerate().any(|(i, n)| all[..i].contains(n))).then_some(c)
    }

    fn eat(&mut self, s: &str) -> bool {
        self.rest = self.rest.trim_start();
        let after = self.rest.strip_prefix(s);
        self.rest = after.unwrap_or(self.rest);
        after.is_some()
    }

    fn expect(&mut self, s: &str) -> Option<()> {
        self.eat(s).then_some(())
    }

    /// 名字、关键字或数；没有为空串
    fn word(&mut self) -> &'a str {
        let rest = self.rest.trim_start();
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))).unwrap_or(rest.len());
        let (word, rest) = rest.split_at(end);
        self.rest = rest;
        word
    }

    fn name(&mut self) -> Option<&'a str> {
        Some(self.word()).filter(|w| !w.is_empty())
    }

    /// 以 `,` 分隔、`close` 收尾的各项
    fn list<T>(&mut self, close: &str, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let mut out = Vec::new();
        if self.eat(close) {
            return Some(out);
        }
        loop {
            out.push(item(self)?);
            if !self.eat(",") {
                self.expect(close)?;
                return Some(out);
            }
        }
    }

    /// 读完了
    fn done(&self) -> Option<()> {
        self.rest.trim_start().is_empty().then_some(())
    }

    fn expr(&mut self) -> Option<Parsed> {
        let (mut l, mut symbolic) = self.term()?;
        loop {
            let minus = if self.eat("+") {
                false
            } else if self.eat("-") {
                true
            } else {
                return Some((l, symbolic));
            };
            let (r, s) = self.term()?;
            l = if minus { l.sub(r) } else { l.add(r) };
            symbolic &= s;
        }
    }

    fn term(&mut self) -> Option<Parsed> {
        let (mut l, mut symbolic) = self.factor()?;
        loop {
            let k = if self.eat("*") {
                AffineBin::Mul
            } else {
                let before = self.rest;
                match self.word() {
                    "floordiv" => AffineBin::FloorDiv,
                    "ceildiv" => AffineBin::CeilDiv,
                    "mod" => AffineBin::Mod,
                    _ => {
                        self.rest = before;
                        return Some((l, symbolic));
                    }
                }
            };
            let (r, s) = self.factor()?;
            // 乘法至少一边、除法与取模的右边只能由符号与常量组成
            if !(s || k == AffineBin::Mul && symbolic) {
                return None;
            }
            l = AffineExpr::binary(k, l, r);
            symbolic &= s;
        }
    }

    fn factor(&mut self) -> Option<Parsed> {
        let digit = |s: &str| s.starts_with(|c: char| c.is_ascii_digit());
        if self.eat("-") {
            if digit(self.rest.trim_start()) {
                return self.word().parse().ok().map(|v: i64| (Const(-v), true));
            }
            let (e, symbolic) = self.factor()?;
            return Some((Const(-1).mul(e), symbolic));
        }
        if self.eat("(") {
            let e = self.expr()?;
            self.expect(")")?;
            return Some(e);
        }
        let w = self.name()?;
        if w == "symbol" && self.eat("(") {
            let (e, _) = self.expr()?;
            self.expect(")")?;
            return Some((e, true));
        }
        if digit(w) {
            return w.parse().ok().map(|v| (Const(v), true));
        }
        let at = |names: &[&str]| names.iter().position(|n| *n == w).map(|i| i as u32);
        at(&self.dims).map(|d| (Dim(d), false)).or_else(|| at(&self.syms).map(|s| (Sym(s), true)))
    }
}

impl AffineMap {
    /// 投影置换：每个结果都是不同的维（MLIR `isProjectedPermutation`，不允许常量 0）
    pub fn is_projected_permutation(&self) -> bool {
        let mut seen = vec![false; self.dims as usize];
        self.results.iter().all(|e| match e {
            AffineExpr::Dim(d) if (*d as usize) < seen.len() && !seen[*d as usize] => {
                seen[*d as usize] = true;
                true
            }
            _ => false,
        })
    }

    /// 作 vector transfer 的置换映射时，`in_bounds`（`[true, false, ..]`）里有可能越界的维：结果不是常量（广播维总在界内）、
    /// 对应项又没写 `true`（缺项按 `false`）。同 MLIR `VectorTransferOpInterface::hasOutOfBoundsDim`
    pub fn has_out_of_bounds_dim(&self, ctx: &Context, in_bounds: Attr) -> bool {
        let b: &[Attr] = match ctx.attr_data(in_bounds) {
            AttrData::Array(xs) => xs,
            _ => &[],
        };
        self.results.iter().enumerate().any(|(i, e)| !matches!(e, Const(_)) && !b.get(i).is_some_and(|&x| *ctx.attr_data(x) == AttrData::Bool(true)))
    }

    /// 写法 `(d0)[s0] -> (d0 + s0)`，可带尖括号；读不出、不是仿射的为 `None`
    pub fn parse(text: &str) -> Option<Self> {
        let mut c = Cur::new(text)?;
        c.expect("->")?;
        c.expect("(")?;
        let results = c.list(")", |c| c.expr().map(|(e, _)| e))?;
        c.done()?;
        Some(Self { dims: c.dims.len() as u32, syms: c.syms.len() as u32, results })
    }

    #[inline]
    pub fn identity(n: u32) -> Self {
        Self { dims: n, syms: 0, results: (0..n).map(Dim).collect() }
    }

    #[inline]
    pub fn constant(c: i64) -> Self {
        Self { dims: 0, syms: 0, results: vec![Const(c)] }
    }

    #[inline]
    pub fn is_identity(&self) -> bool {
        self.dims as usize == self.results.len() && self.results.iter().enumerate().all(|(i, r)| *r == Dim(i as u32))
    }

    pub fn single_constant(&self) -> Option<i64> {
        match &self.results[..] {
            [r] => r.as_const(),
            _ => None,
        }
    }

    #[inline]
    pub fn simplified(&self) -> Self {
        Self { results: self.results.iter().map(|r| r.simplify(self.dims, self.syms)).collect(), ..self.clone() }
    }

    pub fn compose(&self, other: &AffineMap) -> Self {
        let dims: Vec<AffineExpr> = other.results.iter().map(|r| r.replace(&[], &(0..other.syms).map(|s| Sym(s + self.syms)).collect::<Vec<_>>())).collect();
        let syms: Vec<AffineExpr> = (0..self.syms).map(Sym).collect();
        let results = self.results.iter().map(|r| r.replace(&dims, &syms)).collect();
        Self { dims: other.dims, syms: self.syms + other.syms, results }.simplified()
    }

    #[inline]
    pub fn replace(&self, dims: &[AffineExpr], syms: &[AffineExpr], ndims: u32, nsyms: u32) -> Self {
        Self { dims: ndims, syms: nsyms, results: self.results.iter().map(|r| r.replace(dims, syms)).collect() }
    }

    #[inline]
    pub fn uses_dim(&self, d: u32) -> bool {
        self.results.iter().any(|r| r.is_function_of_dim(d))
    }
}

impl AffineSet {
    /// 写法 `(d0)[s0] : (d0 - s0 >= 0)`，可带尖括号；读不出、不是仿射的为 `None`
    pub fn parse(text: &str) -> Option<Self> {
        let mut c = Cur::new(text)?;
        c.expect(":")?;
        c.expect("(")?;
        let constraints = c.list(")", |c| {
            let (l, _) = c.expr()?;
            let (eq, flip) = if c.eat(">=") {
                (false, false)
            } else if c.eat("<=") {
                (false, true)
            } else {
                c.expect("==")?;
                (true, false)
            };
            let (r, _) = c.expr()?;
            Some((if flip { r.sub(l) } else { l.sub(r) }, eq))
        })?;
        c.done()?;
        Some(Self { dims: c.dims.len() as u32, syms: c.syms.len() as u32, constraints })
    }
}

/// 步长布局 `strided<[4, 1], offset: 2>`；动态的为 [`Shaped::DYNAMIC`]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StridedLayout {
    pub strides: Vec<i64>,
    pub offset: i64,
}

impl AffineMap {
    /// 映射属性 `a` 的操作数个数（维度加符号）；不是映射为 0
    pub(crate) fn inputs_of(ctx: &Context, a: Attr) -> usize {
        AffineMap::of(a, ctx).map_or(0, |m| (m.dims + m.syms) as usize)
    }
}

/// `affine_map<..>`
impl AttrTrait for AffineMap {
    const DIALECT: &str = "builtin";
    const NAME: &str = "affine_map";

    fn from_attr(a: &AttrData, ctx: &Context) -> Option<Self> {
        AffineMap::parse(crate::Const::builtin_in(ctx, a, Self::NAME)?)
    }

    fn to_attr(&self, ctx: &Context) -> AttrData {
        AttrData::Builtin { name: ctx.sym(Self::NAME), body: ctx.sym(&format!("<{self}>")), ty: None }
    }
}

/// `affine_set<..>`
impl AttrTrait for AffineSet {
    const DIALECT: &str = "builtin";
    const NAME: &str = "affine_set";

    fn from_attr(a: &AttrData, ctx: &Context) -> Option<Self> {
        AffineSet::parse(crate::Const::builtin_in(ctx, a, Self::NAME)?)
    }

    fn to_attr(&self, ctx: &Context) -> AttrData {
        AttrData::Builtin { name: ctx.sym(Self::NAME), body: ctx.sym(&format!("<{self}>")), ty: None }
    }
}

/// `strided<..>`
impl AttrTrait for StridedLayout {
    const DIALECT: &str = "builtin";
    const NAME: &str = "strided";

    fn from_attr(a: &AttrData, ctx: &Context) -> Option<Self> {
        let inner = crate::Const::builtin_in(ctx, a, Self::NAME)?.trim().strip_prefix('<')?.strip_suffix('>')?;
        let (list, rest) = inner.split_once(']')?;
        let num = |t: &str| if t.trim() == "?" { Some(Shaped::DYNAMIC) } else { t.trim().parse().ok() };
        let strides = list.trim_start().strip_prefix('[')?.split(',').filter(|t| !t.trim().is_empty()).map(num).collect::<Option<_>>()?;
        let offset = match rest.split_once("offset:") {
            Some((_, o)) => num(o)?,
            None => 0,
        };
        Some(Self { strides, offset })
    }

    fn to_attr(&self, ctx: &Context) -> AttrData {
        let num = |n: i64| if n == Shaped::DYNAMIC { String::from("?") } else { format!("{n}") };
        let list = self.strides.iter().map(|&n| num(n)).collect::<Vec<_>>().join(", ");
        let body = if self.offset == 0 { format!("<[{list}]>") } else { format!("<[{list}], offset: {}>", num(self.offset)) };
        AttrData::Builtin { name: ctx.sym(Self::NAME), body: ctx.sym(&body), ty: None }
    }
}

/// 作 memref 布局时
impl AffineMap {
    /// 恒等的 `affine_map<..>`
    pub(crate) fn is_identity_attr(ctx: &Context, a: Attr) -> bool {
        AffineMap::of(a, ctx).is_some_and(|m| m.is_identity())
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use mlircontext::{AttrTrait, Context};

    use super::{AffineMap, AffineSet, StridedLayout};
    use crate::{Const, Shaped};

    /// 读入时化简、改名、括号只留必要的
    #[test]
    fn maps() {
        for (text, want) in [
            ("<(i, j)[n] -> (i + j * 2, n)>", "(d0, d1)[s0] -> (d0 + d1 * 2, s0)"),
            ("(d0) -> (-d0, d0 - 3, -5)", "(d0) -> (-d0, d0 - 3, -5)"),
            ("(d0) -> ((d0 * 4) floordiv 2, d0 mod 1, (d0 + 1) ceildiv 3)", "(d0) -> (d0 * 2, 0, (d0 + 1) ceildiv 3)"),
            ("(d0, d1) -> (d0 * symbol(d1))", "(d0, d1) -> (d0 * d1)"),
            ("()[] -> ()", "() -> ()"),
        ] {
            assert_eq!(AffineMap::parse(text).map(|m| format!("{m}")).as_deref(), Some(want), "{text}");
        }
        // 两维相乘、除以维度（化简后消掉的也算）、没有的名字、重名、多出的字、放不下的数
        for bad in ["(d0, d1) -> (d0 * d1)", "(d0) -> (4 mod d0)", "(d0, d1) -> ((d0 - d0) * d1)", "(d0) -> (d1)", "(d0)[d0] -> (d0)", "(d0) -> (d0) x", "() -> (9223372036854775808)", "(d0,) -> (d0)"] {
            assert_eq!(AffineMap::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn sets() {
        for (text, want) in [
            ("(d0)[s0] : (d0 >= 1, d0 <= s0, d0 == 0)", "(d0)[s0] : (d0 - 1 >= 0, -d0 + s0 >= 0, d0 == 0)"),
            ("(d0) : (d0 <= 0)", "(d0) : (-d0 >= 0)"),
            ("() : ()", "() : (0 == 0)"),
        ] {
            assert_eq!(AffineSet::parse(text).map(|m| format!("{m}")).as_deref(), Some(want), "{text}");
        }
        assert_eq!(AffineSet::parse("(d0) : (d0 > 0)"), None);
        assert_eq!(AffineSet::parse("(d0) : (d0)"), None);
    }

    /// 经属性互转；名字不同的读不出
    #[test]
    fn attrs() {
        let ctx = Context::new();
        let m = AffineMap::identity(2).attr(&ctx);
        assert_eq!(Const::builtin(&ctx, m, "affine_map"), Some("<(d0, d1) -> (d0, d1)>"));
        assert_eq!(AffineMap::of(m, &ctx), Some(AffineMap::identity(2)));
        assert_eq!(AffineSet::of(m, &ctx), None);
        let s = StridedLayout::of(Const::builtin_attr(&ctx, "strided", "<[?,1], offset:?>", None), &ctx).unwrap();
        assert_eq!(s, StridedLayout { strides: [Shaped::DYNAMIC, 1].into(), offset: Shaped::DYNAMIC });
        assert_eq!(Const::builtin(&ctx, s.attr(&ctx), "strided"), Some("<[?, 1], offset: ?>"));
        assert_eq!(StridedLayout::of(m, &ctx), None);
    }
}

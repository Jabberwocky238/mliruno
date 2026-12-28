use crate::Str;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use crate::Attribute;
use text::{Cmp, Expr, Map, Op, Set};

/// The text of an affine map or affine set as written, read on the way to an `AffineMap` /
/// `AffineSet` (never kept: those are the IR's one representation)
mod text {
    use crate::Error;
    use alloc::boxed::Box;
    use alloc::vec::Vec;
    use core::fmt::{self, Display, Formatter, Write};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Op {
        Add,
        Sub,
        Mul,
        FloorDiv,
        CeilDiv,
        Mod,
    }

    impl Op {
        fn binds(self) -> u8 {
            match self {
                Self::Add | Self::Sub => 1,
                _ => 2,
            }
        }

        fn sides(self) -> (u8, u8) {
            match self.binds() {
                1 => (1, 2),
                _ => (3, 3),
            }
        }

        fn word(self) -> &'static str {
            match self {
                Self::Add => "+",
                Self::Sub => "-",
                Self::Mul => "*",
                Self::FloorDiv => "floordiv",
                Self::CeilDiv => "ceildiv",
                Self::Mod => "mod",
            }
        }

        fn of(word: &str) -> Option<Self> {
            Some(match word {
                "+" => Self::Add,
                "-" => Self::Sub,
                "*" => Self::Mul,
                "floordiv" => Self::FloorDiv,
                "ceildiv" => Self::CeilDiv,
                "mod" => Self::Mod,
                _ => return None,
            })
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Expr<'a> {
        Id(&'a str),
        Const(i64),
        Neg(Box<Expr<'a>>),
        Bin(Op, Box<Expr<'a>>, Box<Expr<'a>>),
        Symbol(Box<Expr<'a>>),
    }

    impl<'a> Expr<'a> {
        fn binds(&self) -> u8 {
            match self {
                Self::Bin(op, ..) => op.binds(),
                Self::Neg(_) => 2,
                _ => 4,
            }
        }

        #[inline]
        pub fn show<'s>(&'s self, args: &'s [(&'s str, &'s str)]) -> Shown<'s, 'a> {
            Shown { expr: self, args }
        }

        fn write(&self, f: &mut Formatter<'_>, args: &[(&str, &str)], outer: u8) -> fmt::Result {
            let paren = self.binds() < outer;
            if paren {
                f.write_char('(')?;
            }
            match self {
                Self::Id(n) => f.write_str(args.iter().find(|(name, _)| name == n).map_or(*n, |(_, text)| text))?,
                Self::Const(v) => write!(f, "{v}")?,
                Self::Symbol(e) => {
                    f.write_str("symbol(")?;
                    e.write(f, args, 0)?;
                    f.write_char(')')?;
                }
                Self::Neg(e) => {
                    f.write_char('-')?;
                    e.write(f, args, 3)?;
                }
                Self::Bin(op, a, b) => {
                    let (l, r) = op.sides();
                    a.write(f, args, l)?;
                    write!(f, " {} ", op.word())?;
                    b.write(f, args, r)?;
                }
            }
            if paren {
                f.write_char(')')?;
            }
            Ok(())
        }
    }

    pub struct Shown<'s, 'a> {
        expr: &'s Expr<'a>,
        args: &'s [(&'s str, &'s str)],
    }

    impl Display for Shown<'_, '_> {
        #[inline]
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            self.expr.write(f, self.args, 0)
        }
    }

    impl Display for Expr<'_> {
        #[inline]
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            self.write(f, &[], 0)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Map<'a> {
        pub dims: Vec<&'a str>,
        pub syms: Option<Vec<&'a str>>,
        pub results: Vec<Expr<'a>>,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Cmp {
        Eq,
        Ge,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Set<'a> {
        pub dims: Vec<&'a str>,
        pub syms: Option<Vec<&'a str>>,
        pub constraints: Vec<(Expr<'a>, Cmp)>,
    }

    struct Cur<'a> {
        src: &'a str,
        at: usize,
    }

    impl<'a> Cur<'a> {
        #[inline]
        fn new(src: &'a str) -> Self {
            Self { src, at: 0 }
        }

        #[inline]
        fn ws(&mut self) {
            self.at += self.src[self.at..].len() - self.src[self.at..].trim_start().len();
        }

        #[inline]
        fn rest(&mut self) -> &'a str {
            self.ws();
            &self.src[self.at..]
        }

        #[inline]
        fn eat(&mut self, s: &str) -> bool {
            let hit = self.rest().starts_with(s);
            self.at += if hit { s.len() } else { 0 };
            hit
        }

        #[inline]
        fn expect(&mut self, s: &str) -> Result<(), Error> {
            if self.eat(s) { Ok(()) } else { Err(Error(alloc::format!("affine: expected `{s}` at `{}`", self.rest()))) }
        }

        fn word(&mut self) -> &'a str {
            let rest = self.rest();
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))).unwrap_or(rest.len());
            self.at += end;
            &rest[..end]
        }

        fn names(&mut self, open: &str, close: &str) -> Result<Vec<&'a str>, Error> {
            self.expect(open)?;
            let mut out: Vec<&'a str> = Vec::new();
            if self.eat(close) {
                return Ok(out);
            }
            loop {
                let w = self.word();
                if w.is_empty() {
                    return Err(Error(alloc::format!("affine: expected a name at `{}`", self.rest())));
                }
                out.push(w);
                if !self.eat(",") {
                    self.expect(close)?;
                    return Ok(out);
                }
            }
        }

        fn expr(&mut self) -> Result<Expr<'a>, Error> {
            let mut lhs = self.term()?;
            loop {
                let Some(op) = ["+", "-"].into_iter().find(|o| self.eat(o)).and_then(Op::of) else { return Ok(lhs) };
                lhs = Expr::Bin(op, Box::new(lhs), Box::new(self.term()?));
            }
        }

        fn term(&mut self) -> Result<Expr<'a>, Error> {
            let mut lhs = self.factor()?;
            loop {
                let save = self.at;
                self.ws();
                let op = if self.eat("*") {
                    Op::Mul
                } else {
                    match Op::of(self.word()) {
                        Some(op @ (Op::FloorDiv | Op::CeilDiv | Op::Mod)) => op,
                        _ => {
                            self.at = save;
                            return Ok(lhs);
                        }
                    }
                };
                lhs = Expr::Bin(op, Box::new(lhs), Box::new(self.factor()?));
            }
        }

        fn factor(&mut self) -> Result<Expr<'a>, Error> {
            if self.eat("-") {
                let rest = self.rest();
                if rest.starts_with(|c: char| c.is_ascii_digit()) {
                    let w = self.word();
                    return w.parse().map(|v: i64| Expr::Const(-v)).map_err(|_| Error(alloc::format!("affine: bad number `-{w}`")));
                }
                return Ok(Expr::Neg(Box::new(self.factor()?)));
            }
            if self.eat("(") {
                let e = self.expr()?;
                self.expect(")")?;
                return Ok(e);
            }
            let w = self.word();
            if w == "symbol" && self.rest().starts_with('(') {
                self.expect("(")?;
                let e = self.expr()?;
                self.expect(")")?;
                return Ok(Expr::Symbol(Box::new(e)));
            }
            match (w.is_empty(), w.starts_with(|c: char| c.is_ascii_digit())) {
                (true, _) => Err(Error(alloc::format!("affine: expected a term at `{}`", self.rest()))),
                (_, true) => w.parse().map(Expr::Const).map_err(|_| Error(alloc::format!("affine: bad number `{w}`"))),
                _ => Ok(Expr::Id(w)),
            }
        }

        #[inline]
        fn header(&mut self) -> Result<(Vec<&'a str>, Option<Vec<&'a str>>), Error> {
            let dims = self.names("(", ")")?;
            let syms = self.rest().starts_with('[').then(|| self.names("[", "]")).transpose()?;
            Ok((dims, syms))
        }

        fn list<T>(&mut self, mut item: impl FnMut(&mut Self) -> Result<T, Error>) -> Result<Vec<T>, Error> {
            self.expect("(")?;
            let mut out = Vec::new();
            if self.eat(")") {
                return Ok(out);
            }
            loop {
                out.push(item(self)?);
                if !self.eat(",") {
                    self.expect(")")?;
                    return Ok(out);
                }
            }
        }

        #[inline]
        fn done(&mut self) -> Result<(), Error> {
            if self.rest().is_empty() { Ok(()) } else { Err(Error(alloc::format!("affine: trailing `{}`", self.rest()))) }
        }
    }

    impl Expr<'_> {
        fn symbolic(&self, syms: &[&str]) -> bool {
            match self {
                Self::Id(n) => syms.contains(n),
                Self::Const(_) | Self::Symbol(_) => true,
                Self::Neg(e) => e.symbolic(syms),
                Self::Bin(_, a, b) => a.symbolic(syms) && b.symbolic(syms),
            }
        }

        fn affine(&self, syms: &[&str]) -> Result<(), Error> {
            match self {
                Self::Id(_) | Self::Const(_) => Ok(()),
                Self::Neg(e) | Self::Symbol(e) => e.affine(syms),
                Self::Bin(op, a, b) => {
                    a.affine(syms)?;
                    b.affine(syms)?;
                    match op {
                        Op::Mul if !a.symbolic(syms) && !b.symbolic(syms) => Err(Error("non-affine expression: at least one of the multiply operands has to be either a constant or symbolic".into())),
                        Op::FloorDiv | Op::CeilDiv | Op::Mod if !b.symbolic(syms) => Err(Error(alloc::format!("non-affine expression: right operand of {} has to be either a constant or symbolic", op.word()))),
                        _ => Ok(()),
                    }
                }
            }
        }
    }

    fn distinct(dims: &[&str], syms: Option<&Vec<&str>>) -> Result<(), Error> {
        let all: Vec<&str> = dims.iter().chain(syms.into_iter().flatten()).copied().collect();
        match all.iter().enumerate().find(|(i, n)| all[..*i].contains(n)) {
            Some((_, n)) => Err(Error(alloc::format!("redefinition of identifier '{n}'"))),
            None => Ok(()),
        }
    }

    impl Map<'_> {
        pub fn check(&self) -> Result<(), Error> {
            distinct(&self.dims, self.syms.as_ref())?;
            let syms = self.syms.as_deref().unwrap_or(&[]);
            self.results.iter().try_for_each(|e| e.affine(syms))
        }
    }

    impl Set<'_> {
        pub fn check(&self) -> Result<(), Error> {
            distinct(&self.dims, self.syms.as_ref())?;
            let syms = self.syms.as_deref().unwrap_or(&[]);
            self.constraints.iter().try_for_each(|(e, _)| e.affine(syms))
        }
    }

    impl<'a> TryFrom<&'a str> for Map<'a> {
        type Error = Error;

        fn try_from(body: &'a str) -> Result<Self, Error> {
            let mut c = Cur::new(body);
            let (dims, syms) = c.header()?;
            c.expect("->")?;
            let results = c.list(Cur::expr)?;
            c.done()?;
            Ok(Self { dims, syms, results })
        }
    }

    impl<'a> TryFrom<&'a str> for Set<'a> {
        type Error = Error;

        fn try_from(body: &'a str) -> Result<Self, Error> {
            let mut c = Cur::new(body);
            let (dims, syms) = c.header()?;
            c.expect(":")?;
            let constraints = c.list(|c| {
                let lhs = c.expr()?;
                let (cmp, flip) = if c.eat(">=") {
                    (Cmp::Ge, false)
                } else if c.eat("<=") {
                    (Cmp::Ge, true)
                } else if c.eat("==") {
                    (Cmp::Eq, false)
                } else {
                    return Err(Error(alloc::format!("affine: expected `== affine-expr` or `>= affine-expr` at end of affine constraint, at `{}`", c.rest())));
                };
                let rhs = c.expr()?;
                let e = match (flip, rhs) {
                    (false, Expr::Const(0)) => lhs,
                    (true, Expr::Const(0)) => Expr::Neg(Box::new(lhs)),
                    (false, rhs) => Expr::Bin(Op::Sub, Box::new(lhs), Box::new(rhs)),
                    (true, rhs) => Expr::Bin(Op::Sub, Box::new(rhs), Box::new(lhs)),
                };
                Ok((e, cmp))
            })?;
            c.done()?;
            Ok(Self { dims, syms, constraints })
        }
    }

    fn commas<T: Display>(f: &mut Formatter<'_>, xs: &[T]) -> fmt::Result {
        for (i, x) in xs.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{x}")?;
        }
        Ok(())
    }

    fn header(f: &mut Formatter<'_>, dims: &[&str], syms: Option<&Vec<&str>>) -> fmt::Result {
        f.write_char('(')?;
        commas(f, dims)?;
        f.write_char(')')?;
        match syms {
            Some(syms) => {
                f.write_char('[')?;
                commas(f, syms)?;
                f.write_char(']')
            }
            None => Ok(()),
        }
    }

    impl Display for Map<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            header(f, &self.dims, self.syms.as_ref())?;
            f.write_str(" -> (")?;
            commas(f, &self.results)?;
            f.write_char(')')
        }
    }

    impl Display for Set<'_> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            header(f, &self.dims, self.syms.as_ref())?;
            f.write_str(" : (")?;
            for (i, (e, cmp)) in self.constraints.iter().enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{e} {} 0", if *cmp == Cmp::Ge { ">=" } else { "==" })?;
            }
            f.write_char(')')
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bin {
    Add,
    Mul,
    Mod,
    FloorDiv,
    CeilDiv,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AffineExpr {
    Dim(u32),
    Sym(u32),
    Const(i64),
    Bin(Bin, Box<AffineExpr>, Box<AffineExpr>),
}

use AffineExpr::{Const, Dim, Sym};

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

impl AffineExpr {
    #[inline]
    pub fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 { a } else { Self::gcd(b, a % b) }
    }

    #[inline]
    fn raw(k: Bin, l: AffineExpr, r: AffineExpr) -> Self {
        AffineExpr::Bin(k, Box::new(l), Box::new(r))
    }

    #[inline]
    pub fn as_const(&self) -> Option<i64> {
        if let Const(c) = self { Some(*c) } else { None }
    }

    fn bin(&self) -> Option<(Bin, &AffineExpr, &AffineExpr)> {
        match self {
            AffineExpr::Bin(k, l, r) => Some((*k, l, r)),
            _ => None,
        }
    }

    #[inline]
    fn bin_of(&self, k: Bin) -> Option<(&AffineExpr, &AffineExpr)> {
        self.bin().filter(|b| b.0 == k).map(|b| (b.1, b.2))
    }

    pub fn is_symbolic_or_constant(&self) -> bool {
        match self {
            Const(_) | Sym(_) => true,
            Dim(_) => false,
            AffineExpr::Bin(_, l, r) => l.is_symbolic_or_constant() && r.is_symbolic_or_constant(),
        }
    }

    pub fn is_pure_affine(&self) -> bool {
        match self {
            Const(_) | Sym(_) | Dim(_) => true,
            AffineExpr::Bin(Bin::Add, l, r) => l.is_pure_affine() && r.is_pure_affine(),
            AffineExpr::Bin(Bin::Mul, l, r) => l.is_pure_affine() && r.is_pure_affine() && (l.as_const().is_some() || r.as_const().is_some()),
            AffineExpr::Bin(_, l, r) => l.is_pure_affine() && r.as_const().is_some(),
        }
    }

    pub fn largest_known_divisor(&self) -> i64 {
        match self {
            Dim(_) | Sym(_) => 1,
            Const(c) => c.abs(),
            AffineExpr::Bin(Bin::CeilDiv | Bin::FloorDiv, l, r) => match r.as_const() {
                Some(c) if c != 0 => {
                    let d = l.largest_known_divisor();
                    if d % c == 0 { (d / c).abs() } else { 1 }
                }
                _ => 1,
            },
            AffineExpr::Bin(Bin::Mul, l, r) => l.largest_known_divisor().wrapping_mul(r.largest_known_divisor()),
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

    pub fn is_function_of_sym(&self, s: u32) -> bool {
        match self {
            Sym(x) => *x == s,
            AffineExpr::Bin(_, l, r) => l.is_function_of_sym(s) || r.is_function_of_sym(s),
            _ => false,
        }
    }

    pub fn binary(k: Bin, l: AffineExpr, r: AffineExpr) -> Self {
        match k {
            Bin::Add => l.add(r),
            Bin::Mul => l.mul(r),
            Bin::FloorDiv => l.floor_div(r),
            Bin::CeilDiv => l.ceil_div(r),
            Bin::Mod => l.modulo(r),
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
        Self::raw(Bin::Add, l, r)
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
        let lbin = lhs.bin_of(Bin::Add);
        if let (Some((ll, lr)), Some(r)) = (lbin, rc)
            && let Some(lrc) = lr.as_const()
        {
            return Some(ll.clone().add_const(lrc + r));
        }
        let (c1, first) = match lhs.bin_of(Bin::Mul) {
            Some((l, r)) if r.as_const().is_some() => (r.as_const().expect("const"), l),
            _ => (1, lhs),
        };
        let rmul = rhs.bin_of(Bin::Mul);
        let (c2, second) = match rmul {
            Some((l, r)) if r.as_const().is_some() => (r.as_const().expect("const"), l),
            _ => (1, rhs),
        };
        if first == second {
            return Some(AffineExpr::binary(Bin::Mul, first.clone(), Const(c1 + c2)));
        }
        if let Some((ll, lr)) = lbin
            && let Some(lrc) = lr.as_const()
        {
            return Some(ll.clone().add(rhs.clone()).add(Const(lrc)));
        }
        let (_, rl, rr) = rhs.bin()?;
        if rr.as_const() == Some(-1)
            && let Some((lrl, lrr)) = rl.bin_of(Bin::Mul)
        {
            let (fl, fr) = lrl.bin_of(Bin::FloorDiv)?;
            if fr == lrr && lhs == fl {
                return Some(lhs.clone().modulo(lrr.clone()));
            }
        }
        let (llrhs, rlrhs) = rl.bin_of(Bin::FloorDiv)?;
        if !matches!(rhs.bin(), Some((Bin::Mul, ..))) {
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
        Self::raw(Bin::Mul, l, r)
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
        if let Some((ll, lr)) = lhs.bin_of(Bin::Mul)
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
        Self::raw(Bin::FloorDiv, self, o)
    }

    fn simplify_floor_div(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        // MLIR's `x floordiv x` where it is defined
        if lhs == rhs && rhs.as_const().is_none_or(|c| c >= 1) {
            return Some(Const(1));
        }
        let r = rhs.as_const().filter(|c| *c != 0)?;
        if let Some(l) = lhs.as_const() {
            if l == i64::MIN && r == -1 {
                return None;
            }
            return Some(Const(floor_div(l, r)));
        }
        if r == 1 {
            return Some(lhs.clone());
        }
        if let Some((ll, lr)) = lhs.bin_of(Bin::Mul)
            && let Some(lrc) = lr.as_const()
            && lrc % r == 0
        {
            return Some(ll.clone().mul_const(lrc / r));
        }
        if let Some((ll, lr)) = lhs.bin_of(Bin::Add)
            && (ll.largest_known_divisor() % r == 0 || lr.largest_known_divisor() % r == 0)
        {
            return Some(ll.clone().floor_div(Const(r)).add(lr.clone().floor_div(Const(r))));
        }
        None
    }

    pub fn ceil_div(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_ceil_div(&self, &o) {
            return s;
        }
        Self::raw(Bin::CeilDiv, self, o)
    }

    fn simplify_ceil_div(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        // MLIR's `x ceildiv x` where it is defined
        if lhs == rhs && rhs.as_const().is_none_or(|c| c >= 1) {
            return Some(Const(1));
        }
        let r = rhs.as_const().filter(|c| *c != 0)?;
        if let Some(l) = lhs.as_const() {
            if l == i64::MIN && r == -1 {
                return None;
            }
            return Some(Const(ceil_div(l, r)));
        }
        if r == 1 {
            return Some(lhs.clone());
        }
        if let Some((ll, lr)) = lhs.bin_of(Bin::Mul)
            && let Some(lrc) = lr.as_const()
            && lrc % r == 0
        {
            return Some(ll.clone().mul_const(lrc / r));
        }
        None
    }

    pub fn modulo(self, o: AffineExpr) -> Self {
        if let Some(s) = Self::simplify_mod(&self, &o) {
            return s;
        }
        Self::raw(Bin::Mod, self, o)
    }

    fn simplify_mod(lhs: &AffineExpr, rhs: &AffineExpr) -> Option<AffineExpr> {
        // MLIR's `x mod x` where it is defined
        if lhs == rhs && rhs.as_const().is_none_or(|c| c >= 1) {
            return Some(Const(0));
        }
        let r = rhs.as_const().filter(|c| *c >= 1)?;
        if let Some(l) = lhs.as_const() {
            return Some(Const(modulo(l, r)));
        }
        if lhs.largest_known_divisor() % r == 0 {
            return Some(Const(0));
        }
        if let Some((ll, lr)) = lhs.bin_of(Bin::Add) {
            if ll.largest_known_divisor() % r == 0 {
                return Some(lr.clone().modulo(Const(r)));
            }
            if lr.largest_known_divisor() % r == 0 {
                return Some(ll.clone().modulo(Const(r)));
            }
        }
        if let Some((ll, lr)) = lhs.bin_of(Bin::Mod)
            && let Some(i) = lr.as_const()
            && i >= 1
            && modulo(i, r) == 0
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

    pub fn from_flat(flat: &[i64], dims: u32, syms: u32, locals: &[AffineExpr]) -> AffineExpr {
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
        match self.bin_of(Bin::Add) {
            Some((l, r)) => {
                l.summands(out);
                r.summands(out);
            }
            None => out.push(self.clone()),
        }
    }

    fn negated(&self) -> Option<&AffineExpr> {
        let (l, r) = self.bin_of(Bin::Mul)?;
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
            let Some((ml, mr)) = inner.bin_of(Bin::Mod) else { continue };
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

    fn can_divide_by_symbol(&self, pos: u32, op: Bin, from_mul: bool) -> bool {
        match self {
            Const(c) => *c == 0,
            Dim(_) => false,
            Sym(s) => *s == pos,
            AffineExpr::Bin(Bin::Add, l, r) => l.can_divide_by_symbol(pos, op, false) && r.can_divide_by_symbol(pos, op, false),
            AffineExpr::Bin(Bin::Mod, l, r) => l.can_divide_by_symbol(pos, Bin::Mod, false) && r.can_divide_by_symbol(pos, Bin::Mod, false),
            AffineExpr::Bin(Bin::Mul, l, r) => l.can_divide_by_symbol(pos, op, true) || r.can_divide_by_symbol(pos, op, true),
            AffineExpr::Bin(k, l, _) => *k == op && !from_mul && l.can_divide_by_symbol(pos, *k, false),
        }
    }

    fn symbolic_divide(&self, pos: u32, op: Bin) -> Option<AffineExpr> {
        Some(match self {
            Const(c) => {
                if *c != 0 {
                    return None;
                }
                Const(0)
            }
            Dim(_) => return None,
            Sym(_) => Const(1),
            AffineExpr::Bin(Bin::Add, l, r) => AffineExpr::binary(Bin::Add, l.symbolic_divide(pos, op)?, r.symbolic_divide(pos, op)?),
            AffineExpr::Bin(Bin::Mod, l, r) => AffineExpr::binary(Bin::Mod, l.symbolic_divide(pos, Bin::Mod)?, r.symbolic_divide(pos, Bin::Mod)?),
            AffineExpr::Bin(Bin::Mul, l, r) => {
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
            AffineExpr::Bin(k @ (Bin::Add | Bin::Mul), l, r) => AffineExpr::binary(*k, l.simplify_semi(dims, syms), r.simplify_semi(dims, syms)),
            AffineExpr::Bin(k, l, r) => {
                let (sl, sr) = (l.simplify_semi(dims, syms), r.simplify_semi(dims, syms));
                if Self::mod_of_mod_subtraction(&sl, &sr, dims, syms) {
                    return Const(0);
                }
                let Sym(pos) = sr else { return AffineExpr::binary(*k, sl, sr) };
                if !l.can_divide_by_symbol(pos, *k, false) {
                    return AffineExpr::binary(*k, sl, sr);
                }
                if *k == Bin::Mod {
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
            AffineExpr::Bin(Bin::Add, ..) => {
                let rhs = self.stack.pop()?;
                let lhs = self.stack.last_mut()?;
                lhs.iter_mut().zip(rhs).for_each(|(a, b)| *a += b);
            }
            AffineExpr::Bin(Bin::Mul, _, r) => {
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
            AffineExpr::Bin(Bin::Mod, _, r) => {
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
            AffineExpr::Bin(k @ (Bin::FloorDiv | Bin::CeilDiv), _, r) => {
                let ceil = *k == Bin::CeilDiv;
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
        if k != Bin::Add {
            open(f);
            if k == Bin::Mul && r.as_const() == Some(-1) {
                f.push('-');
                l.print(f, Strength::Strong, n);
                return close(f);
            }
            l.print(f, Strength::Strong, n);
            f.push_str(match k {
                Bin::Mul => " * ",
                Bin::FloorDiv => " floordiv ",
                Bin::CeilDiv => " ceildiv ",
                _ => " mod ",
            });
            r.print(f, Strength::Strong, n);
            return close(f);
        }
        open(f);
        if let Some((rl, rr)) = r.bin_of(Bin::Mul)
            && let Some(c) = rr.as_const()
        {
            if c == -1 {
                l.print(f, Strength::Weak, n);
                f.push_str(" - ");
                rl.print(f, if matches!(rl, AffineExpr::Bin(Bin::Add, ..)) { Strength::Strong } else { Strength::Weak }, n);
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

/// What dims and symbols print as (`d{i}` / `s{i}` beyond them)
#[derive(Default)]
struct Names<'n> {
    dims: &'n [String],
    syms: &'n [String],
}

impl AffineExpr {
    /// The expression with dim `i` written as `dims[i]` and symbol `j` as `syms[j]`: an affine
    /// op's subscripts, its operands in place of the map's dims and symbols
    pub fn show_with(&self, dims: &[String], syms: &[String]) -> String {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffineMap {
    pub dims: u32,
    pub syms: u32,
    pub results: Vec<AffineExpr>,
}

impl fmt::Display for AffineMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dims: Vec<String> = (0..self.dims).map(|i| format!("d{i}")).collect();
        write!(f, "({})", dims.join(", "))?;
        if self.syms != 0 {
            let syms: Vec<String> = (0..self.syms).map(|i| format!("s{i}")).collect();
            write!(f, "[{}]", syms.join(", "))?;
        }
        let results: Vec<String> = self.results.iter().map(|r| format!("{r}")).collect();
        write!(f, " -> ({})", results.join(", "))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AffineSet {
    pub dims: u32,
    pub syms: u32,
    pub constraints: Vec<(AffineExpr, bool)>,
}

impl fmt::Display for AffineSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dims: Vec<String> = (0..self.dims).map(|i| format!("d{i}")).collect();
        write!(f, "({})", dims.join(", "))?;
        if self.syms != 0 {
            let syms: Vec<String> = (0..self.syms).map(|i| format!("s{i}")).collect();
            write!(f, "[{}]", syms.join(", "))?;
        }
        let cs: Vec<String> = self.constraints.iter().map(|(e, eq)| format!("{e} {}", if *eq { "== 0" } else { ">= 0" })).collect();
        // (MLIR's AffineSet::print: no constraints as the one that always holds)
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
    pub fn replace_sub(&self, from: &AffineExpr, to: &AffineExpr) -> AffineExpr {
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
        use Bin as B;
        Ok(match self {
            AffineExpr::Const(c) => Some(*c),
            AffineExpr::Dim(d) => consts.get(*d as usize).copied().flatten(),
            AffineExpr::Sym(s) => consts.get((dims + s) as usize).copied().flatten(),
            AffineExpr::Bin(k, l, r) => {
                let (Some(a), Some(b)) = (l.const_eval(dims, consts)?, r.const_eval(dims, consts)?) else { return Ok(None) };
                match k {
                    B::Add => Some(a.wrapping_add(b)),
                    B::Mul => Some(a.wrapping_mul(b)),
                    B::Mod => {
                        if b < 1 {
                            return Err(());
                        }
                        Some(a.rem_euclid(b))
                    }
                    B::FloorDiv | B::CeilDiv => {
                        if b == 0 {
                            return Err(());
                        }
                        let q = a / b;
                        let exact = a % b == 0;
                        Some(match k {
                            B::FloorDiv if !exact && ((a < 0) != (b < 0)) => q - 1,
                            B::CeilDiv if !exact && ((a < 0) == (b < 0)) => q + 1,
                            _ => q,
                        })
                    }
                }
            }
        })
    }
}

impl AffineExpr {
    pub fn bound(&self, nd: u32, ns: u32, lbs: &[Option<i64>], ubs: &[Option<i64>], upper: bool) -> Option<i64> {
        use Bin as B;
        if let AffineExpr::Bin(k, l, r) = self {
            match k {
                B::FloorDiv => {
                    let c = r.as_const().filter(|c| *c >= 1)?;
                    return Some(l.bound(nd, ns, lbs, ubs, upper)?.div_euclid(c));
                }
                B::CeilDiv => {
                    let c = r.as_const().filter(|c| *c >= 1)?;
                    let b = l.bound(nd, ns, lbs, ubs, upper)?;
                    return Some(-((-b).div_euclid(c)));
                }
                B::Mod => {
                    if let Some(c) = r.as_const().filter(|c| *c >= 1) {
                        let lb = l.bound(nd, ns, lbs, ubs, false);
                        let ub = l.bound(nd, ns, lbs, ubs, upper);
                        if let (Some(lb), Some(ub)) = (lb, ub)
                            && lb.div_euclid(c) == ub.div_euclid(c)
                        {
                            return Some(if upper { ub.rem_euclid(c) } else { lb.rem_euclid(c) });
                        }
                        return Some(if upper { c - 1 } else { 0 });
                    }
                }
                _ => {}
            }
        }
        let (flat, locals) = self.flatten(nd, ns)?;
        if locals > 0 {
            return None;
        }
        let mut b: i64 = 0;
        for i in 0..(nd + ns) as usize {
            if flat[i] > 0 {
                b += (if upper { ubs[i] } else { lbs[i] })? * flat[i];
            } else if flat[i] < 0 {
                b += (if upper { lbs[i] } else { ubs[i] })? * flat[i];
            }
        }
        Some(b + flat.last()?)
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

impl AffineExpr {
    fn of(e: &Expr<'_>, names: &[(&str, AffineExpr)]) -> Option<Self> {
        Some(match e {
            Expr::Id(n) => names.iter().find(|(m, _)| m == n)?.1.clone(),
            Expr::Const(v) => Const(*v),
            Expr::Neg(x) => Const(-1).mul(Self::of(x, names)?),
            Expr::Symbol(x) => Self::of(x, names)?,
            Expr::Bin(op, l, r) => {
                let (l, r) = (Self::of(l, names)?, Self::of(r, names)?);
                match op {
                    Op::Add => l.add(r),
                    Op::Sub => l.sub(r),
                    Op::Mul => l.mul(r),
                    Op::FloorDiv => l.floor_div(r),
                    Op::CeilDiv => l.ceil_div(r),
                    Op::Mod => l.modulo(r),
                }
            }
        })
    }

    #[inline]
    fn names<'n>(dims: &[&'n str], syms: Option<&Vec<&'n str>>) -> Vec<(&'n str, AffineExpr)> {
        let dims = dims.iter().enumerate().map(|(i, n)| (*n, Dim(i as u32)));
        dims.chain(syms.into_iter().flatten().enumerate().map(|(i, n)| (*n, Sym(i as u32)))).collect()
    }
}

impl TryFrom<&Map<'_>> for AffineMap {
    type Error = ();

    #[inline]
    fn try_from(m: &Map<'_>) -> Result<Self, ()> {
        let names = AffineExpr::names(&m.dims, m.syms.as_ref());
        let results = m.results.iter().map(|r| AffineExpr::of(r, &names)).collect::<Option<_>>().ok_or(())?;
        Ok(Self { dims: m.dims.len() as u32, syms: m.syms.as_ref().map_or(0, Vec::len) as u32, results })
    }
}

impl TryFrom<&Set<'_>> for AffineSet {
    type Error = ();

    #[inline]
    fn try_from(s: &Set<'_>) -> Result<Self, ()> {
        let names = AffineExpr::names(&s.dims, s.syms.as_ref());
        let constraints = s.constraints.iter().map(|(e, cmp)| Some((AffineExpr::of(e, &names)?.sub(Const(0)), *cmp == Cmp::Eq))).collect::<Option<_>>().ok_or(())?;
        Ok(Self { dims: s.dims.len() as u32, syms: s.syms.as_ref().map_or(0, Vec::len) as u32, constraints })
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
    pub fn has_out_of_bounds_dim(&self, in_bounds: &Attribute<'_>) -> bool {
        let b: Vec<bool> = match in_bounds {
            Attribute::Array(xs) => xs.iter().map(|x| matches!(x, Attribute::Bool(true))).collect(),
            _ => Vec::new(),
        };
        self.results.iter().enumerate().any(|(i, e)| !matches!(e, AffineExpr::Const(_)) && !b.get(i).copied().unwrap_or(false))
    }

    #[inline]
    fn unbracket(text: &str) -> &str {
        let t = text.trim();
        t.strip_prefix('<').and_then(|x| x.strip_suffix('>')).unwrap_or(t)
    }

    #[inline]
    pub fn parse(text: &str) -> Option<Self> {
        let m = Map::try_from(Self::unbracket(text)).ok()?;
        m.check().ok()?;
        Self::try_from(&m).ok()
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

    #[inline]
    pub fn uses_sym(&self, s: u32) -> bool {
        self.results.iter().any(|r| r.is_function_of_sym(s))
    }
}

impl AffineSet {
    #[inline]
    pub fn parse(text: &str) -> Option<Self> {
        let s = Set::try_from(AffineMap::unbracket(text)).ok()?;
        s.check().ok()?;
        Self::try_from(&s).ok()
    }
}

impl TryFrom<&Attribute<'_>> for AffineMap {
    type Error = ();

    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        match a {
            Attribute::Builtin { name, body, .. } if name == "affine_map" => AffineMap::parse(body).ok_or(()),
            _ => Err(()),
        }
    }
}

impl TryFrom<&Attribute<'_>> for AffineSet {
    type Error = ();

    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        match a {
            Attribute::Builtin { name, body, .. } if name == "affine_set" => AffineSet::parse(body).ok_or(()),
            _ => Err(()),
        }
    }
}

impl From<&AffineMap> for Attribute<'_> {
    #[inline]
    fn from(m: &AffineMap) -> Self {
        Attribute::Builtin { name: Str::Borrowed("affine_map"), body: Str::Owned(format!("<{m}>")), ty: None }
    }
}

impl From<&AffineSet> for Attribute<'_> {
    #[inline]
    fn from(s: &AffineSet) -> Self {
        Attribute::Builtin { name: Str::Borrowed("affine_set"), body: Str::Owned(format!("<{s}>")), ty: None }
    }
}

/// `affine_map<..>` 属性的结构化形式
impl crate::AttrTrait for AffineMap {}

/// `affine_set<..>` 属性的结构化形式
impl crate::AttrTrait for AffineSet {}

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::arith::Constant;
use mlirformat::{Attribute, Error, NamedAttr, Op, Type};

use crate::{Body, OpData, OpId, Quiet, Rewriter};


#[derive(Clone, Copy, Debug)]
pub struct RegSlots<'s>(pub &'s [&'s str]);

impl<'a> From<RegSlots<'_>> for Attribute<'a> {
    fn from(s: RegSlots<'_>) -> Self {
        Attribute::Array(s.0.iter().map(|x| Attribute::Str { lit: String::from(*x).into(), ty: None }).collect())
    }
}

impl RegSlots<'_> {
    pub fn of(op: &OpData<'_>) -> Result<Vec<String>, Error> {
        match op.get("slots") {
            Some(Attribute::Array(s)) => s
                .iter()
                .map(|x| match x {
                    Attribute::Str { lit, .. } => Ok(lit.to_string()),
                    _ => Err(Error(format!("slot {x}"))),
                })
                .collect(),
            _ => Ok(Vec::new()),
        }
    }
}

#[derive(Clone, Debug)]
pub enum A {
    Bool(bool),
    Int(i128),
    F32(f32),
    Sym(String),
    In(String, String),
    Str(String),
    Raw(Attribute<'static>),
}

impl From<bool> for A {
    fn from(v: bool) -> Self {
        A::Bool(v)
    }
}

macro_rules! ints {
    ($($t:ty),*) => {$(
        impl From<$t> for A {
            fn from(v: $t) -> Self {
                A::Int(v.into())
            }
        }
    )*};
}

ints!(u8, u16, u32, u64, i32, i64);

impl From<f32> for A {
    fn from(v: f32) -> Self {
        A::F32(v)
    }
}

impl From<Attribute<'static>> for A {
    fn from(v: Attribute<'static>) -> Self {
        A::Raw(v)
    }
}

impl A {
    pub fn sym(s: impl Into<String>) -> A {
        A::Sym(s.into())
    }

    pub fn within(memory: impl Into<String>, s: impl Into<String>) -> A {
        A::In(memory.into(), s.into())
    }

    pub fn str(s: impl Into<String>) -> A {
        A::Str(s.into())
    }
}

impl<'a> From<A> for Attribute<'a> {
    fn from(v: A) -> Self {
        match v {
            A::Bool(b) => Attribute::Bool(b),
            A::Int(i) => Attribute::Int { lit: if i < 0 { i.to_string() } else { format!("{i:#x}") }.into(), ty: None },
            A::F32(f) => Attribute::Float { lit: format!("{f:?}").into(), ty: Some(Type::Float(mlirformat::FloatKind::F32)) },
            A::Sym(s) => Attribute::SymbolRef(vec![s.into()]),
            A::In(m, s) => Attribute::SymbolRef(vec![m.into(), s.into()]),
            A::Str(s) => Attribute::Str { lit: s.into(), ty: None },
            A::Raw(a) => a,
        }
    }
}

impl A {
    pub fn dict<'a>(entries: Vec<(&str, A)>) -> Attribute<'a> {
        Attribute::Dict(entries.into_iter().map(|(n, v)| NamedAttr { name: String::from(n).into(), value: Some(v.into()) }).collect())
    }
}

pub trait WithAttrs {
    fn with_attrs(self, attrs: Vec<(&str, A)>) -> Self;
}

impl WithAttrs for OpData<'_> {
    fn with_attrs(mut self, attrs: Vec<(&str, A)>) -> Self {
        for (n, v) in attrs {
            self.set(n, v.into());
        }
        self
    }
}

pub struct Attrs<'r, 'a>(pub &'r [NamedAttr<'a>]);

impl<'r, 'a> Attrs<'r, 'a> {
    pub fn get(&self, name: &str) -> Option<&'r Attribute<'a>> {
        self.0.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref())
    }

    fn need(&self, name: &str) -> Result<&'r Attribute<'a>, Error> {
        self.get(name).ok_or_else(|| Error(format!("no {name}")))
    }

    pub fn int(&self, name: &str) -> Result<Option<i64>, Error> {
        self.get(name).map(Self::as_int).transpose()
    }

    pub fn need_int(&self, name: &str) -> Result<i64, Error> {
        Self::as_int(self.need(name)?)
    }

    pub fn bool(&self, name: &str) -> Result<Option<bool>, Error> {
        self.get(name)
            .map(|a| match a {
                Attribute::Bool(b) => Ok(*b),
                Attribute::Unit => Ok(true),
                a => Err(Error(format!("{name}: {a} is not a boolean"))),
            })
            .transpose()
    }

    pub fn str(&self, name: &str) -> Result<&'r str, Error> {
        match self.need(name)? {
            Attribute::Str { lit, .. } => Ok(lit),
            a => Err(Error(format!("{name}: {a} is not a string"))),
        }
    }

    pub fn symbol(&self, name: &str) -> Result<&'r str, Error> {
        Self::as_symbol(self.need(name)?)
    }

    pub fn array(&self, name: &str) -> Result<&'r [Attribute<'a>], Error> {
        match self.get(name) {
            None => Ok(&[]),
            Some(Attribute::Array(v)) => Ok(v),
            Some(a) => Err(Error(format!("{name}: {a} is not an array"))),
        }
    }

    pub fn floats(&self, name: &str) -> Result<Vec<f64>, Error> {
        self.array(name)?.iter().map(Self::as_float).collect()
    }

    pub fn as_int(a: &Attribute<'_>) -> Result<i64, Error> {
        match a {
            Attribute::Int { lit, .. } => match lit.strip_prefix("0x") {
                Some(h) => i64::from_str_radix(h, 16),
                None => lit.parse(),
            }
            .map_err(|_| Error(format!("bad integer {lit}"))),
            a => Err(Error(format!("{a} is not an integer"))),
        }
    }

    fn as_float(a: &Attribute<'_>) -> Result<f64, Error> {
        match a {
            Attribute::Float { lit, .. } => lit.parse().map_err(|_| Error(format!("bad float {lit}"))),
            Attribute::Int { .. } => Self::as_int(a).map(|v| v as f64),
            a => Err(Error(format!("{a} is not a number"))),
        }
    }

    pub fn as_symbol(a: &'r Attribute<'a>) -> Result<&'r str, Error> {
        match a {
            Attribute::SymbolRef(path) if path.len() == 1 => Ok(path[0].trim_matches('"')),
            a => Err(Error(format!("{a} is not a symbol"))),
        }
    }

    pub fn as_dict(a: &'r Attribute<'a>) -> Result<Attrs<'r, 'a>, Error> {
        match a {
            Attribute::Dict(d) => Ok(Attrs(d)),
            a => Err(Error(format!("{a} is not a dictionary"))),
        }
    }
}

pub trait Heads<'a> {
    /// A copy of the op struct `O` that `op` is
    fn head<O: Op<'a> + Clone>(&self, op: OpId) -> Result<O, Error>;
    /// Changes the op struct `O` that `op` is
    fn update<O: Op<'a>>(&mut self, op: OpId, f: impl FnOnce(&mut O)) -> Result<(), Error>;
}

pub trait Updates<'a> {
    fn update<O: Op<'a>>(&mut self, op: OpId, f: impl FnOnce(&mut O)) -> Result<(), Error>;
}

impl<'a> Updates<'a> for Rewriter<'_, 'a> {
    fn update<O: Op<'a>>(&mut self, op: OpId, f: impl FnOnce(&mut O)) -> Result<(), Error> {
        let mut done = Ok(());
        self.modify(op, |b| done = b.update(op, f));
        done
    }
}

impl<'a> Heads<'a> for Body<'a> {
    fn head<O: Op<'a> + Clone>(&self, op: OpId) -> Result<O, Error> {
        self[op].typed::<O>().cloned().ok_or_else(|| Error(format!("`{}` is not the op asked for", self[op].name())))
    }

    fn update<O: Op<'a>>(&mut self, op: OpId, f: impl FnOnce(&mut O)) -> Result<(), Error> {
        let name = String::from(self[op].name());
        let typed = self[op].typed_mut::<O>().ok_or_else(|| Error(format!("`{name}` is not the op asked for")))?;
        f(typed);
        Ok(())
    }
}

#[macro_export]
macro_rules! rewrites {
    (@root _) => { None };
    (@root $root:tt) => { Some($root) };
    ($($(#[$m:meta])* $name:ident($root:tt, $benefit:literal) |$rw:ident, $op:ident| $body:block)*) => {$(
        $(#[$m])*
        pub struct $name;

        impl $crate::Pattern for $name {
            fn name(&self) -> &str {
                stringify!($name)
            }

            fn root(&self) -> Option<&str> {
                $crate::rewrites!(@root $root)
            }

            fn benefit(&self) -> u16 {
                $benefit
            }

            #[allow(unused_variables)]
            fn rewrite(&self, $rw: &mut $crate::Rewriter<'_, '_>, $op: $crate::OpId) -> bool $body
        }
    )*};
}

pub struct Rewrites;

impl Rewrites {
    pub fn apply(body: &mut Body<'_>, op: OpId, patterns: &crate::PatternSet) {
        let config = crate::GreedyConfig { region_simplify: crate::RegionSimplify::Disabled, fold: false, cse_constants: false, ..Default::default() };
        let region = body[op].regions()[0];
        body.apply_greedily(region, patterns, &config);
    }
}

pub trait SinkConstants {
    fn sink_constants(&mut self, shaders: &[OpId]);
}

impl SinkConstants for Body<'_> {
    fn sink_constants(&mut self, shaders: &[OpId]) {
        let mut constants = Vec::new();
        for &f in shaders {
            self.walk(f, &mut |o| {
                if self[o].typed::<Constant>().is_some() {
                    constants.push(o);
                }
            });
        }
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(self, &mut quiet);
        for k in constants {
            let v = rw.body[k].results[0];
            let uses: BTreeSet<OpId> = rw.body[v].uses.iter().map(|u| u.op).collect();
            for user in uses {
                let copy = rw.body[k].op.clone_box();
                rw.set_before(user);
                let c = rw.emit_box(copy);
                let cv = rw.body[c].results[0];
                rw.replace_uses_if(v, cv, |_, u| u.op == user);
            }
            rw.erase_op(k);
        }
    }
}

pub struct Symbol;

impl Symbol {
    pub const ATTR: &str = "sym_name";

    pub fn defined<'r>(a: &'r Attribute<'_>) -> Result<&'r str, Error> {
        match a {
            Attribute::Str { lit, .. } => Ok(lit),
            a => Self::name(a),
        }
    }

    pub fn name<'r>(a: &'r Attribute<'_>) -> Result<&'r str, Error> {
        match a {
            Attribute::SymbolRef(path) if path.len() == 1 => Ok(path[0].trim_matches('"')),
            a => Err(Error(format!("{a} is not a symbol"))),
        }
    }
}

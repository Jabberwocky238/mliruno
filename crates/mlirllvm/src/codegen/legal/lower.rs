//! The walk `legalize` makes over one function: each block rebuilt, in reverse post-order, from
//! the ops its old ops become; a value of the old function is the list of scalars it became.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{llvm, Attribute, Error, FloatKind, NamedAttr, Str, Type};

use super::{ArgAbi, Layout, Legal, Shape, VaList};

#[path = "abi.rs"]
mod abi;
use crate::{BlockId, Body, LlvmAttrs, LlvmTarget, OpId, RegionId, ValueId};

type V = ValueId;
type T = Type<'static>;

/// Index of a dynamic `getelementptr` index in `rawConstantIndices`.
const DYNAMIC: i64 = i32::MIN as i64;

/// `llvm.icmp` predicates.
const EQ: i64 = 0;
const NE: i64 = 1;
const SLT: i64 = 2;
const SGT: i64 = 4;
const ULT: i64 = 6;

/// The most scalars one value may become.
const MAX_LEAVES: usize = 4096;

/// The first variant whose op struct `$n` is, else `None`
macro_rules! first_of {
    ($n:expr; $($t:ty => $v:expr),* $(,)?) => {
        $(if $n.is::<$t>() { Some($v) } else)* { None }
    };
}

/// The binary ops of the input, each as its op struct
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
    SDiv,
    UDiv,
    SRem,
    URem,
    FAdd,
    FSub,
    FMul,
    FDiv,
    FRem,
}

impl Bin {
    fn of(n: &crate::OpNode<'_>) -> Option<Self> {
        first_of!(n;
            llvm::AddOp => Self::Add, llvm::SubOp => Self::Sub, llvm::MulOp => Self::Mul,
            llvm::AndOp => Self::And, llvm::OrOp => Self::Or, llvm::XOrOp => Self::Xor,
            llvm::ShlOp => Self::Shl, llvm::LShrOp => Self::LShr, llvm::AShrOp => Self::AShr,
            llvm::SDivOp => Self::SDiv, llvm::UDivOp => Self::UDiv, llvm::SRemOp => Self::SRem, llvm::URemOp => Self::URem,
            llvm::FAddOp => Self::FAdd, llvm::FSubOp => Self::FSub, llvm::FMulOp => Self::FMul, llvm::FDivOp => Self::FDiv, llvm::FRemOp => Self::FRem,
        )
    }

    /// The op struct it is made as
    fn target<'a>(self) -> Result<LlvmTarget<'a>, Error> {
        Ok(match self {
            Self::Add => crate::map_target!(llvm::AddOp),
            Self::Sub => crate::map_target!(llvm::SubOp),
            Self::Mul => crate::map_target!(llvm::MulOp),
            Self::And => crate::map_target!(llvm::AndOp),
            Self::Or => crate::map_target!(llvm::OrOp),
            Self::Xor => crate::map_target!(llvm::XOrOp),
            Self::Shl => crate::map_target!(llvm::ShlOp),
            Self::LShr => crate::map_target!(llvm::LShrOp),
            Self::AShr => crate::map_target!(llvm::AShrOp),
            Self::SDiv => crate::map_target!(llvm::SDivOp),
            Self::UDiv => crate::map_target!(llvm::UDivOp),
            Self::SRem => crate::map_target!(llvm::SRemOp),
            Self::URem => crate::map_target!(llvm::URemOp),
            Self::FAdd => crate::map_target!(llvm::FAddOp),
            Self::FSub => crate::map_target!(llvm::FSubOp),
            Self::FMul => crate::map_target!(llvm::FMulOp),
            Self::FDiv => crate::map_target!(llvm::FDivOp),
            Self::FRem => return Err(Error("frem is a libcall".into())),
        })
    }

    /// The libgcc soft-float routine's stem (`__addsf3`)
    fn soft(self) -> Option<&'static str> {
        Some(match self {
            Self::FAdd => "add",
            Self::FSub => "sub",
            Self::FMul => "mul",
            Self::FDiv => "div",
            _ => return None,
        })
    }

    /// The libgcc routine's stem for an integer of two registers (`__muldi3`)
    fn wide(self) -> Option<&'static str> {
        Some(match self {
            Self::Mul => "mul",
            Self::SDiv => "div",
            Self::UDiv => "udiv",
            Self::SRem => "mod",
            Self::URem => "umod",
            Self::Shl => "ashl",
            Self::LShr => "lshr",
            Self::AShr => "ashr",
            _ => return None,
        })
    }

    fn shift(self) -> bool {
        matches!(self, Self::Shl | Self::LShr | Self::AShr)
    }
}

/// The casts of the input, each as its op struct
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cast {
    ZExt,
    SExt,
    Trunc,
    PtrToInt,
    IntToPtr,
    SIToFP,
    UIToFP,
    FPToSI,
    FPToUI,
    FPExt,
    FPTrunc,
}

impl Cast {
    fn of(n: &crate::OpNode<'_>) -> Option<Self> {
        first_of!(n;
            llvm::ZExtOp => Self::ZExt, llvm::SExtOp => Self::SExt, llvm::TruncOp => Self::Trunc,
            llvm::PtrToIntOp => Self::PtrToInt, llvm::IntToPtrOp => Self::IntToPtr,
            llvm::SIToFPOp => Self::SIToFP, llvm::UIToFPOp => Self::UIToFP,
            llvm::FPToSIOp => Self::FPToSI, llvm::FPToUIOp => Self::FPToUI,
            llvm::FPExtOp => Self::FPExt, llvm::FPTruncOp => Self::FPTrunc,
        )
    }
}

/// What the walk does with an op of the input, read off its op struct
enum Kind<'a> {
    Constant(Attribute<'a>),
    Zero,
    Bin(Bin),
    FNeg,
    ICmp(i64),
    FCmp(i64),
    Select,
    Cast(Cast),
    Bitcast,
    Freeze,
    Load(i64),
    Store(i64),
    Gep,
    Alloca,
    Call,
    Intrinsic(String),
    Return,
    Br,
    CondBr(usize, usize),
    Switch,
    ExtractValue(Attribute<'a>),
    InsertValue(Attribute<'a>),
    ExtractElement,
    InsertElement,
    Shuffle(Attribute<'a>),
    AddressOf(Attribute<'a>),
    AtomicRmw(i64, i64),
    CmpXchg(i64, i64),
    VaArg,
    Exception,
    Keep,
}

impl<'a> Kind<'a> {
    fn of(n: &crate::OpNode<'a>) -> Self {
        if let Some(c) = n.typed::<llvm::ConstantOp>() {
            return Self::Constant(c.value.clone());
        }
        if let Some(b) = Bin::of(n) {
            return Self::Bin(b);
        }
        if let Some(c) = Cast::of(n) {
            return Self::Cast(c);
        }
        if let Some(c) = n.typed::<llvm::ICmpOp>() {
            return Self::ICmp(c.predicate as i64);
        }
        if let Some(c) = n.typed::<llvm::FCmpOp>() {
            return Self::FCmp(c.predicate as i64);
        }
        if let Some(l) = n.typed::<llvm::LoadOp>() {
            return Self::Load(l.ordering.map_or(0, |o| o as i64));
        }
        if let Some(st) = n.typed::<llvm::StoreOp>() {
            return Self::Store(st.ordering.map_or(0, |o| o as i64));
        }
        if let Some(i) = n.typed::<llvm::CallIntrinsicOp>() {
            return Self::Intrinsic(match &i.intrin {
                Attribute::Str { lit, .. } => String::from(&**lit),
                a => a.to_string(),
            });
        }
        if let Some(b) = n.typed::<llvm::CondBrOp>() {
            return Self::CondBr(b.true_dest_operands.len(), b.false_dest_operands.len());
        }
        if let Some(e) = n.typed::<llvm::ExtractValueOp>() {
            return Self::ExtractValue(e.position.clone());
        }
        if let Some(e) = n.typed::<llvm::InsertValueOp>() {
            return Self::InsertValue(e.position.clone());
        }
        if let Some(sh) = n.typed::<llvm::ShuffleVectorOp>() {
            return Self::Shuffle(sh.mask.clone());
        }
        if let Some(a) = n.typed::<llvm::AddressOfOp>() {
            return Self::AddressOf(a.global_name.clone());
        }
        if let Some(a) = n.typed::<llvm::AtomicRMWOp>() {
            return Self::AtomicRmw(a.bin_op as i64, a.ordering as i64);
        }
        if let Some(a) = n.typed::<llvm::AtomicCmpXchgOp>() {
            return Self::CmpXchg(a.success_ordering as i64, a.failure_ordering as i64);
        }
        // `ub.poison` is what `remove-dead-values` leaves for a value no one reads
        first_of!(n;
            llvm::ZeroOp => Self::Zero, llvm::UndefOp => Self::Zero, llvm::PoisonOp => Self::Zero, mlirformat::ub::PoisonOp => Self::Zero,
            llvm::FNegOp => Self::FNeg, llvm::SelectOp => Self::Select, llvm::BitcastOp => Self::Bitcast, llvm::FreezeOp => Self::Freeze,
            llvm::GEPOp => Self::Gep, llvm::AllocaOp => Self::Alloca, llvm::CallOp => Self::Call,
            llvm::ReturnOp => Self::Return, llvm::BrOp => Self::Br, llvm::SwitchOp => Self::Switch,
            llvm::ExtractElementOp => Self::ExtractElement, llvm::InsertElementOp => Self::InsertElement,
            llvm::VaArgOp => Self::VaArg,
            llvm::InvokeOp => Self::Exception, llvm::LandingpadOp => Self::Exception, llvm::ResumeOp => Self::Exception,
        )
        .unwrap_or(Self::Keep)
    }
}

pub struct Tr<'x, 'a> {
    body: &'x mut Body<'a>,
    legal: &'x Legal,
    layout: &'x Layout,
    map: BTreeMap<V, Vec<V>>,
    blocks: BTreeMap<BlockId, BlockId>,
    region: RegionId,
    cur: BlockId,
    loc: Option<Str<'a>>,
    /// The module's `thread_local` globals.
    tls: &'x alloc::collections::BTreeSet<String>,
    /// How the function returns (`abi::Ret`).
    ret: abi::Ret,
    /// Vectors are kept ([`Legal::vectors`]); off while an op works on the lanes.
    packing: bool,
}

fn int(w: u32) -> T {
    Type::int(w)
}

fn ptr() -> T {
    LlvmType::ptr()
}

fn i8t() -> T {
    int(8)
}

fn int_attr<'a>(v: i64, w: u32) -> Attribute<'a> {
    Attribute::Int { lit: Str::Owned(format!("{v}")), ty: Some(Type::int(w)) }
}

fn dense<'a>(v: &[i64]) -> Attribute<'a> {
    Attribute::dense_i32(v)
}

/// The numbers of an attribute that lists them (`array<i32: ..>`, `dense<[..]>`, `dense<5>`).
pub(super) fn numbers(a: &Attribute<'_>) -> Vec<String> {
    let text: String = match a {
        Attribute::DenseArray { values, .. } => return values.iter().map(|v| v.to_string()).collect(),
        Attribute::Int { lit, .. } => return vec![String::from(&**lit)],
        Attribute::Bool(b) => return vec![String::from(if *b { "1" } else { "0" })],
        Attribute::Builtin { body, .. } => String::from(&**body),
        Attribute::Extended { ext, .. } => String::from(ext.body.as_deref().unwrap_or("")),
        Attribute::Array(xs) => return xs.iter().map(|x| format!("{x}")).map(|s| s.split(':').next().unwrap_or("").trim().to_string()).collect(),
        a => format!("{a}"),
    };
    let t = text.trim().trim_start_matches('<').trim_end_matches('>');
    t.split(|c| c == ',' || c == '[' || c == ']' || c == '(' || c == ')').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect()
}

pub(super) fn parse_int(s: &str) -> Option<i128> {
    let s = s.trim();
    match s {
        "true" => return Some(1),
        "false" => return Some(0),
        _ => {}
    }
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u128::from_str_radix(h, 16).ok().map(|v| v as i128);
    }
    s.parse::<i128>().ok().or_else(|| s.parse::<u128>().ok().map(|v| v as i128))
}

/// A float literal's bits as a float of `bits`.
pub(super) fn parse_float(s: &str, bits: u64) -> Option<u64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u64::from_str_radix(h, 16).ok();
    }
    let v: f64 = match s {
        "inf" | "+inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        "nan" => f64::NAN,
        _ => s.parse().ok()?,
    };
    Some(if bits == 32 { u64::from((v as f32).to_bits()) } else { v.to_bits() })
}

/// The C `memory_order` of an llvm `AtomicOrdering`.
fn c_order(o: i64) -> i64 {
    match o {
        4 => 2,
        5 => 3,
        6 => 4,
        7 => 5,
        _ => 0,
    }
}

impl<'x, 'a> Tr<'x, 'a> {
    pub fn run(body: &'x mut Body<'a>, f: OpId, legal: &'x Legal, layout: &'x Layout, tls: &'x alloc::collections::BTreeSet<String>) -> Result<(), Error> {
        let region = body[f].regions()[0];
        let old: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let order = rpo(body, old[0]);
        let mut tr = Tr { body, legal, layout, map: BTreeMap::new(), blocks: BTreeMap::new(), region, cur: old[0], loc: None, tls, ret: abi::Ret::default(), packing: legal.vectors };
        let Some(func) = tr.body[f].typed::<llvm::LLVMFuncOp>() else { return Err(Error("not an llvm.func".into())) };
        let (arg_attrs, res_attrs) = (abi::Attrs::list(func.arg_attrs.as_ref()), abi::Attrs::list(func.res_attrs.as_ref()));
        let fty = func.function_type.clone();
        let mut params = Vec::new();
        let mut abis = Vec::new();
        for &b in &order {
            let nb = tr.body.add_block(region, &[]);
            tr.blocks.insert(b, nb);
            let mut words = 0;
            for (i, a) in tr.body[b].args.iter().copied().collect::<Vec<_>>().into_iter().enumerate() {
                let t = tr.body[a].ty.owned();
                if b != old[0] {
                    let mut leaves = Vec::new();
                    for (lt, _) in tr.leaves(&t)? {
                        leaves.push(tr.body.add_arg(nb, lt));
                    }
                    tr.map.insert(a, leaves);
                    continue;
                }
                // the parameters as the arguments are passed (`call_op`): a pair on an even word
                if legal.pairs == super::Pairs::All && tr.pair(&t)? && words % 2 == 1 {
                    tr.body.add_arg(nb, int(legal.reg_bits));
                    abis.push(ArgAbi { group: abis.len() as u32 + 1000, size: legal.reg_bits / 8, align: legal.reg_bits / 8, flags: 0 });
                    words += 1;
                }
                let before = tr.body[nb].args.len();
                let attrs = arg_attrs.get(i).cloned().unwrap_or_default();
                // the ABI's parameters are the lanes
                let packing = core::mem::replace(&mut tr.packing, false);
                let p = tr.param(nb, &t, &attrs, i as u32, &mut abis);
                tr.packing = packing;
                let p = p?;
                for k in before..tr.body[nb].args.len() {
                    let lt = tr.body[tr.body[nb].args[k]].ty.owned();
                    words += tr.words(&lt);
                }
                if attrs.sret {
                    tr.ret.sret = tr.body[nb].args.get(before).copied();
                }
                params.push((a, p));
            }
        }
        // the parameters made from what the entry receives
        tr.cur = tr.blocks[&old[0]];
        for (a, p) in params {
            let t = tr.ty(a);
            let packing = core::mem::replace(&mut tr.packing, false);
            let leaves = tr.entry(p);
            tr.packing = packing;
            let leaves = tr.pack_lanes(&t, &leaves?)?;
            tr.map.insert(a, leaves);
        }
        if let Attribute::Type(ft) = &fty
            && let Ok(LlvmType::Func { ret, .. }) = LlvmType::try_from(ft)
        {
            let ret: T = (*ret).clone();
            let r = res_attrs.first().cloned().unwrap_or_default();
            if matches!(tr.layout.shape(&ret)?, Shape::Void) {
                tr.ret.ty = None;
            } else {
                tr.ret.sret = None;
                if let Shape::Int(w) = tr.layout.shape(&ret)?
                    && w < 32
                    && (r.sext || r.zext)
                {
                    tr.ret.ext = Some(r.sext);
                }
                tr.ret.ty = Some(ret);
            }
        }
        for &b in &order {
            tr.cur = tr.blocks[&b];
            for op in tr.body.block_ops(b) {
                tr.loc = tr.body[op].loc().clone();
                let name = tr.body[op].name().to_string();
                tr.op(op).map_err(|e| Error(format!("{name}: {}", e.0)))?;
            }
        }
        tr.packing = false;
        let entry = tr.blocks[&old[0]];
        let params: Vec<T> = tr.body[entry].args.iter().map(|&a| tr.body[a].ty.owned()).collect();
        let rets: Vec<T> = match (&tr.ret.ty, tr.ret.sret, tr.ret.ext) {
            (None, Some(_), _) => vec![ptr()],
            (None, None, _) => Vec::new(),
            (Some(_), _, Some(_)) => vec![int(32)],
            (Some(t), _, None) => tr.packed_types(&t.clone())?,
        };
        let body = tr.body;
        let ops: Vec<OpId> = old.iter().flat_map(|&b| body.block_ops(b)).collect();
        for op in ops.into_iter().rev() {
            body.erase(op);
        }
        let keep: Vec<BlockId> = body[region].blocks.iter().copied().filter(|b| !old.contains(b)).collect();
        body[region].blocks = keep.into();
        let vararg = match &fty {
            Attribute::Type(ft) => matches!(LlvmType::try_from(ft), Ok(LlvmType::Func { vararg: true, .. })),
            _ => false,
        };
        let ret = match rets.len() {
            0 => LlvmType::void(),
            1 => rets[0].clone(),
            _ => LlvmType::literal(rets),
        };
        let ft: T = LlvmType::Func { ret: ret.into(), params, vararg }.into();
        if let Some(func) = body[f].typed_mut::<llvm::LLVMFuncOp>() {
            func.function_type = Attribute::Type(ft);
            func.arg_attrs = None;
            func.res_attrs = None;
        }
        body[f].set("legal.params", Attribute::dense_i64(&abis.iter().map(|a| a.encode()).collect::<Vec<_>>()));
        Ok(())
    }

    // ---- types ----

    fn leaves(&self, t: &Type<'_>) -> Result<Vec<(T, u64)>, Error> {
        let mut out = Vec::new();
        Self::leaves_at(self.layout, self.legal, self.packing, t, 0, &mut out)?;
        Ok(out)
    }

    /// The lanes of each piece a vector of `n` elements of `e` is kept as ([`Legal::vectors`]):
    /// all of them when it is 64 or 128 bits wide, 128 bits' worth when it is a multiple of that.
    fn chunk(layout: &Layout, n: u64, e: &Type<'_>) -> Option<u64> {
        let bits = match layout.shape(e).ok()? {
            Shape::Int(w @ (8 | 16 | 32 | 64)) => u64::from(w),
            Shape::Float(FloatKind::F32) => 32,
            Shape::Float(FloatKind::F64) => 64,
            _ => return None,
        };
        match n * bits {
            64 | 128 if n > 1 => Some(n),
            w if w > 128 && w % 128 == 0 => Some(128 / bits),
            _ => None,
        }
    }

    /// Whether `t` has a vector that is kept ([`chunk`](Self::chunk)) in it.
    fn has_packed(&self, t: &Type<'_>) -> bool {
        match self.layout.shape(t) {
            Ok(Shape::Vector(n, e)) => Self::chunk(self.layout, n, &e).is_some(),
            Ok(Shape::Struct(fields, _)) => fields.iter().any(|f| self.has_packed(f)),
            Ok(Shape::Array(_, e)) => self.has_packed(&e),
            _ => false,
        }
    }

    fn leaves_at(layout: &Layout, legal: &Legal, pack: bool, t: &Type<'_>, at: u64, out: &mut Vec<(T, u64)>) -> Result<(), Error> {
        if out.len() > MAX_LEAVES {
            return Err(Error(format!("a value of type {t} is too large")));
        }
        let r = legal.reg_bits;
        match layout.shape(t)? {
            Shape::Int(w) if w <= r => out.push((int(w), at)),
            Shape::Int(w) if w <= 2 * r => {
                out.push((int(r), at));
                out.push((int(w - r), at + u64::from(r / 8)));
            }
            Shape::Int(w) => return Err(Error(format!("i{w} is wider than two registers"))),
            Shape::Float(FloatKind::F32) if legal.soft_float => out.push((int(32), at)),
            Shape::Float(FloatKind::F64) if legal.soft_float => Self::leaves_at(layout, legal, pack, &int(64), at, out)?,
            Shape::Float(k @ (FloatKind::F32 | FloatKind::F64)) => out.push((Type::Float(k), at)),
            Shape::Float(k) => return Err(Error(format!("{} is not supported", Type::Float(k)))),
            Shape::Ptr => out.push((ptr(), at)),
            Shape::Void => {}
            Shape::Struct(fields, packed) => {
                let offs = layout.offsets(&fields, packed)?;
                for (f, o) in fields.iter().zip(offs) {
                    Self::leaves_at(layout, legal, pack, f, at + o, out)?;
                }
            }
            Shape::Array(n, e) => {
                let s = layout.size(&e)?;
                for i in 0..n {
                    Self::leaves_at(layout, legal, pack, &e, at + i * s, out)?;
                }
            }
            Shape::Vector(n, e) if pack && let Some(c) = Self::chunk(layout, n, &e) => {
                let piece = Type::vector(&[c as i64], &[false], e.clone());
                let s = c * u64::from(layout.bits(&e)?) / 8;
                for i in 0..n / c {
                    out.push((piece.clone(), at + i * s));
                }
            }
            Shape::Vector(n, e) => {
                let s = u64::from(layout.bits(&e)?).div_ceil(8);
                for i in 0..n {
                    Self::leaves_at(layout, legal, pack, &e, at + i * s, out)?;
                }
            }
        }
        Ok(())
    }

    fn count(&self, t: &Type<'_>) -> Result<usize, Error> {
        Ok(self.leaves(t)?.len())
    }

    /// A vector's lanes and element type.
    fn vector(&self, t: &Type<'_>) -> Result<Option<(usize, T)>, Error> {
        Ok(match self.layout.shape(t)? {
            Shape::Vector(n, e) => Some((n as usize, e)),
            _ => None,
        })
    }

    fn shape(&self, t: &Type<'_>) -> Result<Shape, Error> {
        self.layout.shape(t)
    }

    fn width(&self, t: &Type<'_>) -> Result<u32, Error> {
        self.layout.bits(t)
    }

    fn reg(&self) -> u32 {
        self.legal.reg_bits
    }

    /// Whether `t` is one scalar a register holds as it is.
    fn is_wide(&self, t: &Type<'_>) -> Result<bool, Error> {
        Ok(matches!(self.shape(t)?, Shape::Int(w) if w > self.reg()))
    }

    fn is_soft(&self, t: &Type<'_>) -> Result<bool, Error> {
        Ok(self.legal.soft_float && matches!(self.shape(t)?, Shape::Float(_)))
    }

    fn ty(&self, v: V) -> T {
        self.body[v].ty.owned()
    }

    fn get(&self, v: V) -> Result<Vec<V>, Error> {
        self.map.get(&v).cloned().ok_or_else(|| Error("a value used before it is defined".into()))
    }

    fn set(&mut self, v: V, leaves: Vec<V>) {
        self.map.insert(v, leaves);
    }

    // ---- building ----

    /// Puts `op` at the end of the current block, at the current location
    fn put(&mut self, op: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> OpId {
        let op = self.body.create_op(op);
        self.body[op].set_loc(self.loc.clone());
        self.body.insert(op, self.cur, None);
        op
    }

    /// [`put`](Self::put): the op's result
    fn val(&mut self, op: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> V {
        let op = self.put(op);
        self.body[op].results[0]
    }

    /// The llvm op `to` of `ops`, of type `t`
    fn llvm(&mut self, to: LlvmTarget<'a>, ops: &[V], t: T) -> V {
        let op = to.make(self.body, ops, t, &LlvmAttrs::default());
        self.val(op)
    }

    /// An `llvm.icmp` or `llvm.fcmp` of `predicate` (its number)
    fn cmp1(&mut self, float: bool, predicate: i64, lhs: V, rhs: V) -> Result<V, Error> {
        let lhs_ty = self.ty(lhs);
        let bad = || Error(format!("compare predicate {predicate}"));
        Ok(if float {
            let predicate = llvm::FCmpPredicate::try_from(predicate).map_err(|_| bad())?;
            self.val(alloc::boxed::Box::new(llvm::FCmpOp { lhs, rhs, predicate, lhs_ty, res: int(1), ..Default::default() }))
        } else {
            let predicate = llvm::ICmpPredicate::try_from(predicate).map_err(|_| bad())?;
            self.val(alloc::boxed::Box::new(llvm::ICmpOp { lhs, rhs, predicate, lhs_ty, res: int(1), ..Default::default() }))
        })
    }

    /// An `llvm.getelementptr` of `p` by bytes: the constant ones `raw`, [`DYNAMIC`] where `dynamic` says
    fn gep_bytes(&mut self, p: V, raw: i64, dynamic: Vec<V>) -> V {
        let base_ty = self.ty(p);
        let dynamic_indices_ty = dynamic.iter().map(|d| self.ty(*d)).collect();
        let gep = llvm::GEPOp { base: p, dynamic_indices: dynamic, raw_constant_indices: dense(&[raw]), elem_type: Attribute::Type(i8t()), base_ty, dynamic_indices_ty, res: ptr(), ..Default::default() };
        self.val(alloc::boxed::Box::new(gep))
    }

    pub(super) fn load1(&mut self, addr: V, res: T) -> V {
        let addr_ty = self.ty(addr);
        self.val(alloc::boxed::Box::new(llvm::LoadOp { addr, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty, res, ..Default::default() }))
    }

    pub(super) fn store1(&mut self, value: V, addr: V) {
        let (value_ty, addr_ty) = (self.ty(value), self.ty(addr));
        self.put(alloc::boxed::Box::new(llvm::StoreOp { value, addr, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty, addr_ty, ..Default::default() }));
    }

    fn alloca1(&mut self, n: V, elem: T, align: i64) -> V {
        let array_size_ty = self.ty(n);
        self.val(alloc::boxed::Box::new(llvm::AllocaOp { array_size: n, alignment: Some(int_attr(align, 64)), elem_type: Attribute::Type(elem), array_size_ty, res: ptr(), ..Default::default() }))
    }

    fn br(&mut self, dest: BlockId, dest_operands: Vec<V>) {
        let dest_operands_ty = dest_operands.iter().map(|v| self.ty(*v)).collect();
        self.put(alloc::boxed::Box::new(llvm::BrOp { dest, dest_operands, dest_operands_ty, ..Default::default() }));
    }

    fn cond_br1(&mut self, condition: V, true_dest: BlockId, t: Vec<V>, false_dest: BlockId, f: Vec<V>) {
        let true_dest_operands_ty = t.iter().map(|v| self.ty(*v)).collect();
        let false_dest_operands_ty = f.iter().map(|v| self.ty(*v)).collect();
        let br = llvm::CondBrOp { condition, true_dest_operands: t, false_dest_operands: f, true_dest, false_dest, condition_ty: int(1), true_dest_operands_ty, false_dest_operands_ty, ..Default::default() };
        self.put(alloc::boxed::Box::new(br));
    }

    fn cint(&mut self, t: T, v: i128) -> V {
        if matches!(self.shape(&t), Ok(Shape::Ptr)) {
            return self.val(alloc::boxed::Box::new(llvm::ZeroOp { res: t, ..Default::default() }));
        }
        let w = self.width(&t).unwrap_or(64);
        let v = if w >= 128 { v } else { (v << (128 - w)) >> (128 - w) };
        let a = Attribute::integer(v, t.clone());
        self.val(alloc::boxed::Box::new(llvm::ConstantOp { value: a, res: t, ..Default::default() }))
    }

    fn cfloat(&mut self, t: T, bits: u64) -> V {
        let lit = if self.width(&t).unwrap_or(64) == 32 { format!("0x{bits:08X}") } else { format!("0x{bits:016X}") };
        let a = Attribute::Float { lit: Str::Owned(lit), ty: Some(t.clone()) };
        self.val(alloc::boxed::Box::new(llvm::ConstantOp { value: a, res: t, ..Default::default() }))
    }

    /// The scalars of `t` holding `bits` (an integer's, a float's).
    fn consts(&mut self, t: &T, bits: u128) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let w = self.width(&lt)?;
            let part = bits >> (8 * off).min(127);
            let part = if w >= 128 { part } else { part & ((1u128 << w) - 1) };
            out.push(match self.shape(&lt)? {
                Shape::Float(_) => self.cfloat(lt, part as u64),
                _ => self.cint(lt, part as i128),
            });
        }
        Ok(out)
    }

    fn zeros(&mut self, t: &T) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, _) in self.leaves(t)? {
            out.push(match self.shape(&lt)? {
                Shape::Vector(..) => self.val(alloc::boxed::Box::new(llvm::ZeroOp { res: lt, ..Default::default() })),
                Shape::Float(_) => self.cfloat(lt, 0),
                _ => self.cint(lt, 0),
            });
        }
        Ok(out)
    }

    fn call(&mut self, callee: &str, args: &[V], rets: &[T]) -> Vec<V> {
        let arg_tys = args.iter().map(|a| self.ty(*a)).collect();
        let op = self.put(alloc::boxed::Box::new(crate::call_op(callee, args.to_vec(), arg_tys, rets.to_vec())));
        self.body[op].results.iter().copied().collect()
    }

    fn icmp1(&mut self, pred: i64, a: V, b: V) -> V {
        self.cmp1(false, pred, a, b).expect("an icmp predicate")
    }

    fn op2(&mut self, to: LlvmTarget<'a>, a: V, b: V) -> V {
        let t = self.ty(a);
        self.llvm(to, &[a, b], t)
    }

    fn sel1(&mut self, c: V, a: V, b: V) -> V {
        let t = self.ty(a);
        self.llvm(crate::map_target!(llvm::SelectOp), &[c, a, b], t)
    }

    fn sel(&mut self, c: V, a: &[V], b: &[V]) -> Vec<V> {
        a.iter().zip(b).map(|(&x, &y)| self.sel1(c, x, y)).collect()
    }

    /// `p` plus `off` bytes.
    fn at(&mut self, p: V, off: u64) -> V {
        if off == 0 {
            return p;
        }
        self.gep_bytes(p, off as i64, Vec::new())
    }

    fn at_dyn(&mut self, p: V, off: V) -> V {
        self.gep_bytes(p, DYNAMIC, vec![off])
    }

    fn load_leaves(&mut self, t: &T, p: V) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let q = self.at(p, off);
            out.push(self.load1(q, lt));
        }
        Ok(out)
    }

    fn store_leaves(&mut self, t: &T, vals: &[V], p: V) -> Result<(), Error> {
        for ((_, off), &v) in self.leaves(t)?.into_iter().zip(vals) {
            let q = self.at(p, off);
            self.store1(v, q);
        }
        Ok(())
    }

    /// A frame area of `bytes`.
    fn slot(&mut self, bytes: u64, align: u64) -> V {
        let one = self.cint(int(32), 1);
        let ty: T = LlvmType::array(bytes.max(1), i8t());
        self.alloca1(one, ty, align.max(1) as i64)
    }

    /// The integer `v` of `w` bits at the width of a pointer.
    fn to_ptr_int(&mut self, leaves: &[V], w: u32) -> V {
        let p = self.legal.ptr_bits;
        let x = leaves[0];
        let xw = self.width(&self.ty(x)).unwrap_or(w);
        match xw.cmp(&p) {
            core::cmp::Ordering::Equal => x,
            core::cmp::Ordering::Less => self.llvm(crate::map_target!(llvm::SExtOp), &[x], int(p)),
            core::cmp::Ordering::Greater => self.llvm(crate::map_target!(llvm::TruncOp), &[x], int(p)),
        }
    }

    // ---- the ops ----

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        if self.packing {
            let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
            let outs: Vec<V> = self.body[op].results.iter().copied().collect();
            if ins.iter().chain(&outs).any(|&v| self.has_packed(&self.ty(v))) {
                return match self.vector_op(op, &ins, &outs)? {
                    true => Ok(()),
                    false => self.on_lanes(op, &ins, &outs),
                };
            }
        }
        self.scalar_op(op)
    }

    /// An op on kept vectors ([`Legal::vectors`]) as the vector ops the backend selects: false
    /// (nothing built) when it is not one of them.
    fn vector_op(&mut self, op: OpId, ins: &[V], outs: &[V]) -> Result<bool, Error> {
        let one = |tr: &Self, v: V| -> Result<bool, Error> {
            let t = tr.ty(v);
            let l = tr.leaves(&t)?;
            Ok(l.len() == 1 && l[0].0 == t)
        };
        match Kind::of(&self.body[op]) {
            // as they are on each piece (a store / load of a value of several, by their offsets)
            Kind::Zero | Kind::Freeze | Kind::Load(0 | 1) | Kind::Store(0 | 1) | Kind::Br | Kind::CondBr(..) | Kind::ExtractValue(_) | Kind::InsertValue(_) => {
                self.scalar_op(op)?;
                Ok(true)
            }
            Kind::Constant(value) => {
                self.vector_constant(outs[0], &value)?;
                Ok(true)
            }
            // on one condition: each piece selected
            Kind::Select if self.vector(&self.ty(ins[0]))?.is_none() => {
                self.scalar_op(op)?;
                Ok(true)
            }
            // what NEON computes: no divisions, no shifts by a vector, no product of 64-bit lanes
            Kind::Bin(bin)
                if matches!(bin, Bin::Add | Bin::Sub | Bin::And | Bin::Or | Bin::Xor | Bin::FAdd | Bin::FSub | Bin::FMul | Bin::FDiv)
                    || (bin == Bin::Mul && self.vector(&self.ty(outs[0]))?.is_some_and(|(_, e)| self.width(&e).is_ok_and(|w| w < 64))) =>
            {
                let t = self.ty(outs[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let to = bin.target()?;
                let r = a.iter().zip(&b).map(|(&x, &y)| self.op2(to, x, y)).collect();
                let _ = t;
                self.set(outs[0], r);
                Ok(true)
            }
            Kind::FNeg => {
                let a = self.get(ins[0])?;
                let r = a.iter().map(|&x| {
                    let t = self.ty(x);
                    self.llvm(crate::map_target!(llvm::FNegOp), &[x], t)
                }).collect();
                self.set(outs[0], r);
                Ok(true)
            }
            // the same bits in one register
            Kind::Bitcast if one(self, ins[0])? && one(self, outs[0])? && self.width(&self.ty(ins[0]))? == self.width(&self.ty(outs[0]))? => {
                let a = self.get(ins[0])?[0];
                let r = self.llvm(crate::map_target!(llvm::BitcastOp), &[a], self.ty(outs[0]));
                self.set(outs[0], vec![r]);
                Ok(true)
            }
            Kind::ExtractElement if let Some(i) = self.const_of(ins[1]) => {
                let a = self.get(ins[0])?;
                let lanes = (self.vector(&self.ty(ins[0]))?.map_or(1, |(n, _)| n) / a.len()) as i128;
                let piece = a[(i / lanes) as usize];
                let at = self.cint(int(64), i % lanes);
                let et = self.ty(outs[0]);
                let r = self.val(alloc::boxed::Box::new(llvm::ExtractElementOp { vector: piece, position: at, vector_ty: self.ty(piece), position_ty: int(64), res: et, ..Default::default() }));
                self.set(outs[0], vec![r]);
                Ok(true)
            }
            Kind::InsertElement if let Some(i) = self.const_of(ins[2]) => {
                let mut a = self.get(ins[0])?;
                let x = self.get(ins[1])?[0];
                let lanes = (self.vector(&self.ty(ins[0]))?.map_or(1, |(n, _)| n) / a.len()) as i128;
                let k = (i / lanes) as usize;
                let at = self.cint(int(64), i % lanes);
                let pt = self.ty(a[k]);
                a[k] = self.val(alloc::boxed::Box::new(llvm::InsertElementOp { vector: a[k], value: x, position: at, value_ty: self.ty(x), position_ty: int(64), res: pt, ..Default::default() }));
                self.set(outs[0], a);
                Ok(true)
            }
            // the float intrinsics NEON has (`fmla`, `fsqrt`): on each piece
            Kind::Intrinsic(name)
                if matches!(name.strip_prefix("llvm.").unwrap_or(&name).split('.').next(), Some("fmuladd" | "fma")) && self.legal.fma && !self.legal.soft_float
                    || matches!(name.strip_prefix("llvm.").unwrap_or(&name).split('.').next(), Some("sqrt")) =>
            {
                let args: Vec<Vec<V>> = ins.iter().map(|&v| self.get(v)).collect::<Result<_, _>>()?;
                let r = (0..args[0].len())
                    .map(|k| {
                        let res = self.ty(args[0][k]);
                        let f: alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> = match args.len() {
                            1 => alloc::boxed::Box::new(llvm::SqrtOp { in_: args[0][k], res, ..Default::default() }),
                            _ => alloc::boxed::Box::new(llvm::FMulAddOp { a: args[0][k], b: args[1][k], c: args[2][k], res, ..Default::default() }),
                        };
                        self.val(f)
                    })
                    .collect();
                self.set(outs[0], r);
                Ok(true)
            }
            // of one piece (or two) into one: as it is
            Kind::Shuffle(_) if one(self, ins[0])? && one(self, ins[1])? && one(self, outs[0])? => {
                self.keep(op)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A constant of kept vectors: each piece its 64-bit words (`i64` constants, a `<2 x i64>` of
    /// them for a 128-bit piece) as its own type; zero as `llvm.mlir.zero`.
    fn vector_constant(&mut self, r: V, value: &Attribute<'_>) -> Result<(), Error> {
        let t = self.ty(r);
        let (n, e) = self.vector(&t)?.ok_or_else(|| Error(format!("a constant {value} of {t}")))?;
        let elems: Vec<String> = match value {
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => vec![String::from(&**lit)],
            a => numbers(a),
        };
        if !(elems.len() == n || elems.len() == 1) {
            return Err(Error(format!("constant {value} of {t}")));
        }
        let eb = self.width(&e)?;
        let mut bytes: Vec<u8> = Vec::new();
        for i in 0..n {
            let s = &elems[if elems.len() == 1 { 0 } else { i }];
            let bits: u128 = match self.shape(&e)? {
                Shape::Float(k) => u128::from(parse_float(s, super::float_bits(k)).ok_or_else(|| Error(format!("bad float {s}")))?),
                _ => parse_int(s).ok_or_else(|| Error(format!("bad integer {s}")))? as u128,
            };
            bytes.extend_from_slice(&bits.to_le_bytes()[..(eb / 8) as usize]);
        }
        let mut out = Vec::new();
        for (lt, off) in self.leaves(&t)? {
            let size = self.layout.size(&lt)? as usize;
            let piece = &bytes[off as usize..off as usize + size];
            if piece.iter().all(|&b| b == 0) {
                out.push(self.val(alloc::boxed::Box::new(llvm::ZeroOp { res: lt, ..Default::default() })));
                continue;
            }
            let words: Vec<i128> = piece.chunks(8).map(|w| i128::from(i64::from_le_bytes(w.try_into().unwrap_or([0; 8])))).collect();
            let v = if let [w] = words[..] {
                let c = self.cint(int(64), w);
                self.llvm(crate::map_target!(llvm::BitcastOp), &[c], lt)
            } else {
                let vt = Type::vector(&[2], &[false], int(64));
                let mut v = self.val(alloc::boxed::Box::new(llvm::ZeroOp { res: vt.clone(), ..Default::default() }));
                for (i, &w) in words.iter().enumerate() {
                    if w == 0 {
                        continue;
                    }
                    let c = self.cint(int(64), w);
                    let at = self.cint(int(64), i as i128);
                    v = self.val(alloc::boxed::Box::new(llvm::InsertElementOp { vector: v, value: c, position: at, value_ty: int(64), position_ty: int(64), res: vt.clone(), ..Default::default() }));
                }
                if vt == lt { v } else { self.llvm(crate::map_target!(llvm::BitcastOp), &[v], lt) }
            };
            out.push(v);
        }
        self.set(r, out);
        Ok(())
    }

    /// The op on the lanes of its kept vectors, as it is without [`Legal::vectors`]: its
    /// operands taken apart, its results put together.
    fn on_lanes(&mut self, op: OpId, ins: &[V], outs: &[V]) -> Result<(), Error> {
        let mut saved = Vec::new();
        for &v in ins {
            let t = self.ty(v);
            if self.has_packed(&t) && !saved.iter().any(|(s, _)| *s == v) {
                let old = self.get(v)?;
                // a constant's lanes as constants (a divisor stays one), not read out of it
                let lanes = match self.body.def_op(v).filter(|&d| self.body[d].is::<llvm::ConstantOp>()) {
                    Some(d) => {
                        self.packing = false;
                        let r = self.scalar_op(d);
                        self.packing = true;
                        r?;
                        self.get(v)?
                    }
                    None => self.unpack_lanes(&t, &old)?,
                };
                saved.push((v, old));
                self.set(v, lanes);
            }
        }
        self.packing = false;
        let r = self.scalar_op(op);
        self.packing = true;
        for (v, old) in saved {
            self.set(v, old);
        }
        r?;
        for &v in outs {
            let t = self.ty(v);
            if self.has_packed(&t) {
                let lanes = self.get(v)?;
                let packed = self.pack_lanes(&t, &lanes)?;
                self.set(v, packed);
            }
        }
        Ok(())
    }

    /// The lanes of the kept vectors among `t`'s values `vals`, each scalar as it is.
    fn unpack_lanes(&mut self, t: &T, vals: &[V]) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for ((lt, _), &v) in self.leaves(t)?.into_iter().zip(vals) {
            match self.shape(&lt)? {
                Shape::Vector(n, e) => {
                    for i in 0..n {
                        let at = self.cint(int(64), i as i128);
                        out.push(self.val(alloc::boxed::Box::new(llvm::ExtractElementOp { vector: v, position: at, vector_ty: lt.clone(), position_ty: int(64), res: e.clone(), ..Default::default() })));
                    }
                }
                _ => out.push(v),
            }
        }
        Ok(out)
    }

    /// `t`'s values from its lanes ([`unpack_lanes`](Self::unpack_lanes) undone).
    fn pack_lanes(&mut self, t: &T, lanes: &[V]) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        let mut it = lanes.iter().copied();
        for (lt, _) in self.leaves(t)? {
            match self.shape(&lt)? {
                Shape::Vector(n, e) => {
                    let mut v = self.val(alloc::boxed::Box::new(llvm::PoisonOp { res: lt.clone(), ..Default::default() }));
                    for i in 0..n {
                        let x = it.next().ok_or_else(|| Error("too few lanes".into()))?;
                        let at = self.cint(int(64), i as i128);
                        v = self.val(alloc::boxed::Box::new(llvm::InsertElementOp { vector: v, value: x, position: at, value_ty: e.clone(), position_ty: int(64), res: lt.clone(), ..Default::default() }));
                    }
                    out.push(v);
                }
                _ => out.push(it.next().ok_or_else(|| Error("too few lanes".into()))?),
            }
        }
        Ok(out)
    }

    fn scalar_op(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        match Kind::of(&self.body[op]) {
            Kind::Constant(value) => self.constant(op, &value),
            Kind::Zero => {
                let t = self.ty(outs[0]);
                let z = self.zeros(&t)?;
                self.set(outs[0], z);
                Ok(())
            }
            Kind::Bin(bin) => {
                let t = self.ty(outs[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let r = self.bin(bin, &t, &a, &b)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::FNeg => {
                let t = self.ty(outs[0]);
                let a = self.get(ins[0])?;
                let r = self.fneg(&t, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::ICmp(p) => {
                let t = self.ty(ins[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let r = self.icmp(p, &t, &a, &b)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::FCmp(p) => {
                let t = self.ty(ins[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let r = self.fcmp(p, &t, &a, &b)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::Select => {
                let (c, a, b) = (self.get(ins[0])?, self.get(ins[1])?, self.get(ins[2])?);
                let r = if c.len() == 1 {
                    self.sel(c[0], &a, &b)
                } else {
                    let k = a.len() / c.len();
                    let mut r = Vec::new();
                    for (i, &ci) in c.iter().enumerate() {
                        r.extend(self.sel(ci, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k]));
                    }
                    r
                };
                self.set(outs[0], r);
                Ok(())
            }
            Kind::Cast(cast) => {
                let (from, to) = (self.ty(ins[0]), self.ty(outs[0]));
                let a = self.get(ins[0])?;
                let r = self.cast(cast, &from, &to, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::Bitcast => {
                let (from, to) = (self.ty(ins[0]), self.ty(outs[0]));
                let a = self.get(ins[0])?;
                let r = self.bitcast(&from, &to, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            Kind::Freeze => {
                let a = self.get(ins[0])?;
                self.set(outs[0], a);
                Ok(())
            }
            Kind::Load(ordering) => self.load(op, ordering),
            Kind::Store(ordering) => self.store(op, ordering),
            Kind::Gep => self.gep(op),
            Kind::Alloca => self.alloca(op),
            Kind::Call => self.call_op(op),
            Kind::Intrinsic(name) => self.intrinsic(op, &name),
            Kind::Return => {
                let mut vals = Vec::new();
                for &v in &ins {
                    vals.extend(self.get(v)?);
                }
                match (self.ret.ty.clone(), self.ret.sret, self.ret.ext) {
                    (None, Some(p), _) => vals = vec![p],
                    (Some(t), _, Some(signed)) => {
                        if let Shape::Int(w) = self.layout.shape(&t)? {
                            vals = self.resize(w, 32, signed, &vals);
                        }
                    }
                    (Some(t), _, None) => vals = self.pack(&t, &vals)?,
                    _ => {}
                }
                let arg_ty = vals.iter().map(|v| self.ty(*v)).collect();
                self.put(alloc::boxed::Box::new(llvm::ReturnOp { arg: vals, arg_ty, ..Default::default() }));
                Ok(())
            }
            Kind::Br => {
                let to = self.target(self.body[op].successors()[0])?;
                let mut vals = Vec::new();
                for &v in &ins {
                    vals.extend(self.get(v)?);
                }
                self.br(to, vals);
                Ok(())
            }
            Kind::CondBr(nt, nf) => self.cond_br(op, nt, nf),
            Kind::Switch => self.switch(op),
            Kind::ExtractValue(position) => {
                let t = self.ty(ins[0]);
                let path = positions(&position)?;
                let (s, n) = self.range(&t, &path)?;
                let a = self.get(ins[0])?;
                self.set(outs[0], a[s..s + n].to_vec());
                Ok(())
            }
            Kind::InsertValue(position) => {
                let t = self.ty(ins[0]);
                let path = positions(&position)?;
                let (s, n) = self.range(&t, &path)?;
                let mut a = self.get(ins[0])?;
                let x = self.get(ins[1])?;
                if x.len() != n {
                    return Err(Error("an inserted value of the wrong size".into()));
                }
                a.splice(s..s + n, x);
                self.set(outs[0], a);
                Ok(())
            }
            Kind::ExtractElement => {
                let t = self.ty(ins[0]);
                let (n, e) = self.vector(&t)?.ok_or_else(|| Error("extractelement of a scalar".into()))?;
                let k = self.count(&e)?;
                let a = self.get(ins[0])?;
                let r = match self.const_of(ins[1]) {
                    Some(i) => a[i as usize * k..(i as usize + 1) * k].to_vec(),
                    None => {
                        let idx = self.get(ins[1])?[0];
                        let it = self.ty(idx);
                        let mut r = a[..k].to_vec();
                        for i in 1..n {
                            let ci = self.cint(it.clone(), i as i128);
                            let c = self.icmp1(EQ, idx, ci);
                            r = self.sel(c, &a[i * k..(i + 1) * k], &r);
                        }
                        r
                    }
                };
                self.set(outs[0], r);
                Ok(())
            }
            Kind::InsertElement => {
                let t = self.ty(ins[0]);
                let (n, e) = self.vector(&t)?.ok_or_else(|| Error("insertelement into a scalar".into()))?;
                let k = self.count(&e)?;
                let mut a = self.get(ins[0])?;
                let x = self.get(ins[1])?;
                match self.const_of(ins[2]) {
                    Some(i) => {
                        let i = i as usize;
                        a.splice(i * k..(i + 1) * k, x);
                    }
                    None => {
                        let idx = self.get(ins[2])?[0];
                        let it = self.ty(idx);
                        for i in 0..n {
                            let ci = self.cint(it.clone(), i as i128);
                            let c = self.icmp1(EQ, idx, ci);
                            let lane = self.sel(c, &x, &a[i * k..(i + 1) * k]);
                            a.splice(i * k..(i + 1) * k, lane);
                        }
                    }
                }
                self.set(outs[0], a);
                Ok(())
            }
            Kind::Shuffle(mask) => {
                let t = self.ty(ins[0]);
                let (_, e) = self.vector(&t)?.ok_or_else(|| Error("shufflevector of scalars".into()))?;
                let k = self.count(&e)?;
                let mut all = self.get(ins[0])?;
                all.extend(self.get(ins[1])?);
                let mask = positions(&mask)?;
                let mut r = Vec::new();
                for m in mask {
                    if m < 0 {
                        r.extend(self.zeros(&e)?);
                    } else {
                        let m = m as usize;
                        r.extend_from_slice(&all[m * k..(m + 1) * k]);
                    }
                }
                self.set(outs[0], r);
                Ok(())
            }
            Kind::AddressOf(g) if crate::Attrs::as_symbol(&g).ok().is_some_and(|s| self.tls.contains(s)) => {
                let addr = self.val(alloc::boxed::Box::new(llvm::AddressOfOp { global_name: g, res: ptr(), ..Default::default() }));
                let p = self.val(alloc::boxed::Box::new(llvm::ThreadlocalAddressOp { global: addr, global_ty: ptr(), res: ptr(), ..Default::default() }));
                self.set(outs[0], vec![p]);
                Ok(())
            }
            Kind::AtomicRmw(bin, ordering) => self.atomicrmw(op, bin, ordering),
            Kind::CmpXchg(success, failure) => self.cmpxchg(op, success, failure),
            Kind::VaArg => self.va_arg(op),
            Kind::Exception => Err(Error("exceptions are not supported yet".into())),
            Kind::AddressOf(_) | Kind::Keep => self.keep(op),
        }
    }

    /// The op as it is, on its operands' scalars: each operand and result one scalar.
    fn keep(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        let mut vals = Vec::new();
        for &v in &ins {
            let l = self.get(v)?;
            if l.len() != 1 || self.ty(l[0]) != self.ty(v) {
                return Err(Error(format!("an operand of type {} is not supported", self.ty(v))));
            }
            vals.push(l[0]);
        }
        let mut tys = Vec::new();
        for &r in &outs {
            let t = self.ty(r);
            let l = self.leaves(&t)?;
            if l.len() != 1 || l[0].0 != t {
                return Err(Error(format!("a result of type {t} is not supported")));
            }
            tys.push(t);
        }
        if !self.body[op].successors().is_empty() || !self.body[op].regions().is_empty() {
            return Err(Error("successors or regions are not supported".into()));
        }
        // The same op on the operands' scalars: as many operands, of the same types, so only they change
        let _ = tys;
        let mut copy = self.body[op].op.clone_box();
        copy.parts_mut().operands.into_iter().flat_map(|g| g.iter_mut()).zip(vals).for_each(|(o, v)| *o = v);
        let n = self.put(copy);
        for (i, &r) in outs.iter().enumerate() {
            let nr = self.body[n].results[i];
            self.set(r, vec![nr]);
        }
        Ok(())
    }

    fn target(&self, b: BlockId) -> Result<BlockId, Error> {
        self.blocks.get(&b).copied().ok_or_else(|| Error("a branch to a block left out".into()))
    }

    /// The value of the constant integer an op of the old function defines.
    fn const_of(&self, v: V) -> Option<i128> {
        let d = self.body.def_op(v)?;
        match &self.body[d].typed::<llvm::ConstantOp>()?.value {
            Attribute::Bool(b) => Some(i128::from(*b)),
            Attribute::Int { lit, .. } => parse_int(&lit),
            _ => None,
        }
    }

    /// Where the scalars of the part of `t` at `path` start, and how many there are.
    fn range(&self, t: &T, path: &[i64]) -> Result<(usize, usize), Error> {
        let mut start = 0;
        let mut cur = t.clone();
        for &i in path {
            let i = i as usize;
            cur = match self.shape(&cur)? {
                Shape::Struct(fields, _) => {
                    for f in &fields[..i] {
                        start += self.count(f)?;
                    }
                    fields[i].clone()
                }
                Shape::Array(_, e) | Shape::Vector(_, e) => {
                    start += i * self.count(&e)?;
                    e
                }
                _ => return Err(Error(format!("no position {i} in {cur}"))),
            };
        }
        Ok((start, self.count(&cur)?))
    }

    fn constant(&mut self, op: OpId, value: &Attribute<'_>) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let leaves = self.leaves(&t)?;
        if leaves.len() == 1 && leaves[0].0 == t {
            return self.keep(op);
        }
        // a scalar's bits, or each element of a vector or array
        let elems: Vec<String> = match value {
            Attribute::Bool(b) => vec![String::from(if *b { "1" } else { "0" })],
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => vec![String::from(&**lit)],
            Attribute::Str { lit, .. } => {
                let bytes = unescape(&lit);
                bytes.iter().map(|b| format!("{b}")).collect()
            }
            a => numbers(a),
        };
        let (n, e) = match self.shape(&t)? {
            Shape::Vector(n, e) | Shape::Array(n, e) => (n as usize, e),
            _ => (1, t.clone()),
        };
        if !(elems.len() == n || elems.len() == 1) {
            return Err(Error(format!("constant {value} of {t}")));
        }
        let mut out = Vec::new();
        for i in 0..n {
            let s = &elems[if elems.len() == 1 { 0 } else { i }];
            let bits: u128 = match self.shape(&e)? {
                Shape::Float(k) => u128::from(parse_float(s, super::float_bits(k)).ok_or_else(|| Error(format!("bad float {s}")))?),
                _ => parse_int(s).ok_or_else(|| Error(format!("bad integer {s}")))? as u128,
            };
            out.extend(self.consts(&e, bits)?);
        }
        self.set(r, out);
        Ok(())
    }

    // ---- arithmetic ----

    fn bin(&mut self, bin: Bin, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.bin(bin, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if self.is_wide(t)? {
            return self.wide_bin(bin, self.width(t)?, a, b);
        }
        if let Shape::Float(k) = self.shape(t)? {
            if bin == Bin::FRem {
                let f = if k == FloatKind::F32 { "fmodf" } else { "fmod" };
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(f, &args, &rets));
            }
            if self.legal.soft_float {
                let base = bin.soft().ok_or_else(|| Error(format!("{bin:?} without an FPU")))?;
                let f = format!("__{base}{}f3", if k == FloatKind::F32 { "s" } else { "d" });
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(&f, &args, &rets));
            }
        }
        let to = bin.target()?;
        Ok(vec![self.llvm(to, &[a[0], b[0]], t.clone())])
    }

    fn wide_bin(&mut self, bin: Bin, w: u32, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let r = self.reg();
        let (lt, ht) = (int(r), int(w - r));
        Ok(match bin {
            Bin::And | Bin::Or | Bin::Xor => {
                let to = bin.target()?;
                vec![self.llvm(to, &[a[0], b[0]], lt), self.llvm(to, &[a[1], b[1]], ht)]
            }
            Bin::Add => {
                let lo = self.op2(crate::map_target!(llvm::AddOp), a[0], b[0]);
                let c = self.icmp1(ULT, lo, a[0]);
                let c = self.llvm(crate::map_target!(llvm::ZExtOp), &[c], ht.clone());
                let hi = self.op2(crate::map_target!(llvm::AddOp), a[1], b[1]);
                let hi = self.op2(crate::map_target!(llvm::AddOp), hi, c);
                vec![lo, hi]
            }
            Bin::Sub => {
                let lo = self.op2(crate::map_target!(llvm::SubOp), a[0], b[0]);
                let c = self.icmp1(ULT, a[0], b[0]);
                let c = self.llvm(crate::map_target!(llvm::ZExtOp), &[c], ht.clone());
                let hi = self.op2(crate::map_target!(llvm::SubOp), a[1], b[1]);
                let hi = self.op2(crate::map_target!(llvm::SubOp), hi, c);
                vec![lo, hi]
            }
            _ => {
                if w != 2 * r {
                    return Err(Error(format!("{bin:?} of i{w}")));
                }
                let base = bin.wide().ok_or_else(|| Error(format!("{bin:?} of i{w}")))?;
                let f = format!("__{base}{}i3", if w == 128 { "t" } else { "d" });
                if bin.shift() {
                    let amt = if r == 32 { b[0] } else { self.llvm(crate::map_target!(llvm::TruncOp), &[b[0]], int(32)) };
                    self.call(&f, &[a[0], a[1], amt], &[lt, ht])
                } else {
                    self.call(&f, &[a[0], a[1], b[0], b[1]], &[lt, ht])
                }
            }
        })
    }

    fn fneg(&mut self, t: &T, a: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.fneg(&e, &a[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if self.is_soft(t)? {
            let mut out = a.to_vec();
            let top = *out.last().ok_or_else(|| Error("fneg of nothing".into()))?;
            let tt = self.ty(top);
            let w = self.width(&tt)?;
            let m = self.cint(tt, 1i128 << (w - 1));
            let last = out.len() - 1;
            out[last] = self.op2(crate::map_target!(llvm::XOrOp), top, m);
            return Ok(out);
        }
        Ok(vec![self.llvm(crate::map_target!(llvm::FNegOp), &[a[0]], t.clone())])
    }

    fn icmp(&mut self, p: i64, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.icmp(p, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if a.len() == 2 {
            if p == EQ || p == NE {
                let x = self.op2(crate::map_target!(llvm::XOrOp), a[0], b[0]);
                let y = self.op2(crate::map_target!(llvm::XOrOp), a[1], b[1]);
                let y = if self.ty(y) == self.ty(x) { y } else { self.llvm(crate::map_target!(llvm::ZExtOp), &[y], self.ty(x)) };
                let o = self.op2(crate::map_target!(llvm::OrOp), x, y);
                let z = self.cint(self.ty(o), 0);
                return Ok(vec![self.icmp1(p, o, z)]);
            }
            let unsigned = if (2..=5).contains(&p) { p + 4 } else { p };
            let same = self.icmp1(EQ, a[1], b[1]);
            let lo = self.icmp1(unsigned, a[0], b[0]);
            let hi = self.icmp1(p, a[1], b[1]);
            return Ok(vec![self.sel1(same, lo, hi)]);
        }
        Ok(vec![self.icmp1(p, a[0], b[0])])
    }

    fn fcmp(&mut self, p: i64, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.fcmp(p, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if !self.is_soft(t)? {
            return Ok(vec![self.cmp1(true, p, a[0], b[0])?]);
        }
        let s = if matches!(self.shape(t)?, Shape::Float(FloatKind::F32)) { "sf2" } else { "df2" };
        let mut args = a.to_vec();
        args.extend_from_slice(b);
        // the libcall and how its result compares with 0
        let test = |tr: &mut Self, f: &str, pred: i64| {
            let r = tr.call(&format!("__{f}{s}"), &args, &[int(32)])[0];
            let z = tr.cint(int(32), 0);
            tr.icmp1(pred, r, z)
        };
        const SLE: i64 = 3;
        const SGE: i64 = 5;
        Ok(vec![match p {
            0 => self.cint(int(1), 0),
            15 => self.cint(int(1), 1),
            1 => test(self, "eq", EQ),
            2 => test(self, "gt", SGT),
            3 => test(self, "ge", SGE),
            4 => test(self, "lt", SLT),
            5 => test(self, "le", SLE),
            6 => {
                let o = test(self, "unord", EQ);
                let n = test(self, "ne", NE);
                self.op2(crate::map_target!(llvm::AndOp), o, n)
            }
            7 => test(self, "unord", EQ),
            8 => {
                let u = test(self, "unord", NE);
                let e = test(self, "eq", EQ);
                self.op2(crate::map_target!(llvm::OrOp), u, e)
            }
            9 => test(self, "le", SGT),
            10 => test(self, "lt", SGE),
            11 => test(self, "ge", SLT),
            12 => test(self, "gt", SLE),
            13 => test(self, "ne", NE),
            14 => test(self, "unord", NE),
            p => return Err(Error(format!("fcmp predicate {p}"))),
        }])
    }

    /// An integer of `fw` bits as one of `tw`.
    fn resize(&mut self, fw: u32, tw: u32, signed: bool, a: &[V]) -> Vec<V> {
        let r = self.reg();
        if fw == tw {
            return a.to_vec();
        }
        match (fw <= r, tw <= r) {
            (true, true) => {
                let to = if tw > fw {
                    if signed { crate::map_target!(llvm::SExtOp) } else { crate::map_target!(llvm::ZExtOp) }
                } else {
                    crate::map_target!(llvm::TruncOp)
                };
                vec![self.llvm(to, &[a[0]], int(tw))]
            }
            (true, false) => {
                let lo = if fw < r { self.llvm(if signed { crate::map_target!(llvm::SExtOp) } else { crate::map_target!(llvm::ZExtOp) }, &[a[0]], int(r)) } else { a[0] };
                let hi = if signed {
                    let s = self.cint(int(r), i128::from(r - 1));
                    self.op2(crate::map_target!(llvm::AShrOp), lo, s)
                } else {
                    self.cint(int(r), 0)
                };
                let hi = if tw - r < r { self.llvm(crate::map_target!(llvm::TruncOp), &[hi], int(tw - r)) } else { hi };
                vec![lo, hi]
            }
            (false, true) => {
                if tw < r {
                    vec![self.llvm(crate::map_target!(llvm::TruncOp), &[a[0]], int(tw))]
                } else {
                    vec![a[0]]
                }
            }
            (false, false) => {
                let hi = self.resize(fw - r, tw - r, signed, &a[1..]);
                vec![a[0], hi[0]]
            }
        }
    }

    fn cast(&mut self, cast: Cast, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        if let (Some((n, fe)), Some((_, te))) = (self.vector(from)?, self.vector(to)?) {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.cast(cast, &fe, &te, &a[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        let (fs, ts) = (self.shape(from)?, self.shape(to)?);
        let r = self.reg();
        let rets = |tr: &Self, t: &T| -> Result<Vec<T>, Error> { Ok(tr.leaves(t)?.into_iter().map(|(t, _)| t).collect()) };
        Ok(match cast {
            Cast::ZExt | Cast::SExt | Cast::Trunc => {
                let (Shape::Int(fw), Shape::Int(tw)) = (fs, ts) else { return Err(Error(format!("{cast:?} from {from} to {to}"))) };
                self.resize(fw, tw, cast == Cast::SExt, a)
            }
            Cast::PtrToInt => {
                let Shape::Int(w) = ts else { return Err(Error(format!("ptrtoint to {to}"))) };
                let p = self.legal.ptr_bits;
                if w <= r {
                    vec![self.llvm(crate::map_target!(llvm::PtrToIntOp), &[a[0]], int(w))]
                } else {
                    let lo = self.llvm(crate::map_target!(llvm::PtrToIntOp), &[a[0]], int(p));
                    self.resize(p, w, false, &[lo])
                }
            }
            Cast::IntToPtr => vec![self.llvm(crate::map_target!(llvm::IntToPtrOp), &[a[0]], ptr())],
            Cast::SIToFP | Cast::UIToFP => {
                let (Shape::Int(w), Shape::Float(k)) = (fs, ts) else { return Err(Error(format!("{cast:?} from {from} to {to}"))) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.llvm(if cast == Cast::SIToFP { crate::map_target!(llvm::SIToFPOp) } else { crate::map_target!(llvm::UIToFPOp) }, &[a[0]], to.clone())]);
                }
                let signed = cast == Cast::SIToFP;
                let (ew, src) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let x = self.resize(w, ew, signed, a);
                let f = format!("__float{}{src}{}", if signed { "" } else { "un" }, fsuffix(k));
                let rt = rets(self, to)?;
                self.call(&f, &x, &rt)
            }
            Cast::FPToSI | Cast::FPToUI => {
                let (Shape::Float(k), Shape::Int(w)) = (fs, ts) else { return Err(Error(format!("{cast:?} from {from} to {to}"))) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.llvm(if cast == Cast::FPToSI { crate::map_target!(llvm::FPToSIOp) } else { crate::map_target!(llvm::FPToUIOp) }, &[a[0]], to.clone())]);
                }
                let signed = cast == Cast::FPToSI;
                let (ew, dst) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let f = format!("__fix{}{}{dst}", if signed { "" } else { "uns" }, fsuffix(k));
                let rt = rets(self, &int(ew))?;
                let x = self.call(&f, a, &rt);
                self.resize(ew, w, signed, &x)
            }
            Cast::FPExt | Cast::FPTrunc => {
                if !self.legal.soft_float {
                    return Ok(vec![self.llvm(if cast == Cast::FPExt { crate::map_target!(llvm::FPExtOp) } else { crate::map_target!(llvm::FPTruncOp) }, &[a[0]], to.clone())]);
                }
                let f = if cast == Cast::FPExt { "__extendsfdf2" } else { "__truncdfsf2" };
                let rt = rets(self, to)?;
                self.call(f, a, &rt)
            }
        })
    }

    /// The same bits as another type: the scalars as they are, or through memory.
    fn bitcast(&mut self, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        let (fl, tl) = (self.leaves(from)?, self.leaves(to)?);
        if fl.iter().map(|(t, _)| t).eq(tl.iter().map(|(t, _)| t)) {
            return Ok(a.to_vec());
        }
        if fl.len() == 1 && tl.len() == 1 && matches!((self.shape(&fl[0].0)?, self.shape(&tl[0].0)?), (Shape::Int(_), Shape::Int(_))) {
            return Ok(a.to_vec());
        }
        let size = self.layout.size(from)?.max(self.layout.size(to)?);
        let p = self.slot(size, 16);
        self.store_leaves(from, a, p)?;
        self.load_leaves(to, p)
    }

    // ---- memory ----

    fn load(&mut self, op: OpId, ordering: i64) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let p = self.get(self.body[op].operands()[0])?[0];
        if ordering > 1 {
            let n = self.layout.size(&t)?;
            let o = self.cint(int(32), i128::from(c_order(ordering)));
            let it = int((n * 8) as u32);
            let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
            let x = self.call(&format!("__atomic_load_{n}"), &[p, o], &rt);
            let v = self.bitcast_int(&it, &t, &x)?;
            self.set(r, v);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            return self.keep(op);
        }
        let v = self.load_leaves(&t, p)?;
        self.set(r, v);
        Ok(())
    }

    fn store(&mut self, op: OpId, ordering: i64) -> Result<(), Error> {
        let (x, q) = (self.body[op].operands()[0], self.body[op].operands()[1]);
        let t = self.ty(x);
        let vals = self.get(x)?;
        let p = self.get(q)?[0];
        if ordering > 1 {
            let n = self.layout.size(&t)?;
            let it = int((n * 8) as u32);
            let mut args = vec![p];
            args.extend(self.bitcast_int(&t, &it, &vals)?);
            args.push(self.cint(int(32), i128::from(c_order(ordering))));
            self.call(&format!("__atomic_store_{n}"), &args, &[]);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            return self.keep(op);
        }
        self.store_leaves(&t, &vals, p)
    }

    /// Between an integer and a pointer or float of its size.
    fn bitcast_int(&mut self, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        match (self.shape(from)?, self.shape(to)?) {
            (Shape::Int(_), Shape::Ptr) => Ok(vec![self.llvm(crate::map_target!(llvm::IntToPtrOp), &[a[0]], ptr())]),
            (Shape::Ptr, Shape::Int(w)) => Ok(vec![self.llvm(crate::map_target!(llvm::PtrToIntOp), &[a[0]], int(w))]),
            _ => self.bitcast(from, to, a),
        }
    }

    fn gep(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let base = self.get(ins[0])?;
        if base.len() != 1 {
            return Err(Error("a getelementptr over a vector of pointers".into()));
        }
        let Some(g) = self.body[op].typed::<llvm::GEPOp>() else { return Err(Error("not a getelementptr".into())) };
        let Attribute::Type(elem) = &g.elem_type else { return Err(Error("no element type".into())) };
        let (elem, raw) = (elem.owned(), positions(&g.raw_constant_indices)?);
        let mut dynamic = ins[1..].iter().copied();
        let pw = self.legal.ptr_bits;
        let mut konst: i64 = 0;
        let mut terms: Vec<V> = Vec::new();
        let mut cur = elem.clone();
        for (k, &idx) in raw.iter().enumerate() {
            let (stride, next) = if k == 0 {
                (self.layout.size(&elem)?, elem.clone())
            } else {
                match self.shape(&cur)? {
                    Shape::Struct(fields, packed) => {
                        if idx == DYNAMIC {
                            return Err(Error("a dynamic struct index".into()));
                        }
                        let offs = self.layout.offsets(&fields, packed)?;
                        konst += offs[idx as usize] as i64;
                        cur = fields[idx as usize].clone();
                        continue;
                    }
                    Shape::Array(_, e) | Shape::Vector(_, e) => (self.layout.size(&e)?, e),
                    _ => return Err(Error(format!("an index into {cur}"))),
                }
            };
            if idx == DYNAMIC {
                let v = dynamic.next().ok_or_else(|| Error("too few indices".into()))?;
                if let Some(c) = self.const_of(v) {
                    konst = konst.wrapping_add((c as i64).wrapping_mul(stride as i64));
                } else {
                    let w = self.width(&self.ty(v))?;
                    let l = self.get(v)?;
                    let x = self.to_ptr_int(&l, w);
                    let term = if stride == 1 {
                        x
                    } else {
                        let s = self.cint(int(pw), i128::from(stride));
                        self.op2(crate::map_target!(llvm::MulOp), x, s)
                    };
                    terms.push(term);
                }
            } else {
                konst = konst.wrapping_add(idx.wrapping_mul(stride as i64));
            }
            cur = next;
        }
        let mut off: Option<V> = None;
        for t in terms {
            off = Some(match off {
                None => t,
                Some(o) => self.op2(crate::map_target!(llvm::AddOp), o, t),
            });
        }
        let p = match off {
            None if konst == 0 => base[0],
            None if i32::try_from(konst).is_ok() => self.gep_bytes(base[0], konst, Vec::new()),
            o => {
                let o = match o {
                    Some(o) if konst == 0 => o,
                    Some(o) => {
                        let c = self.cint(int(pw), i128::from(konst));
                        self.op2(crate::map_target!(llvm::AddOp), o, c)
                    }
                    None => self.cint(int(pw), i128::from(konst)),
                };
                self.at_dyn(base[0], o)
            }
        };
        self.set(r, vec![p]);
        Ok(())
    }

    fn alloca(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let n = self.body[op].operands()[0];
        let Some(a) = self.body[op].typed::<llvm::AllocaOp>() else { return Err(Error("not an alloca".into())) };
        let Attribute::Type(elem) = &a.elem_type else { return Err(Error("no element type".into())) };
        let elem = elem.owned();
        let given = a.alignment.as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(0) as u64;
        let size = self.layout.size(&elem)?;
        let align = given.max(self.layout.align(&elem)?);
        let p = match self.const_of(n) {
            Some(c) => self.slot(c as u64 * size, align),
            None => {
                let w = self.width(&self.ty(n))?;
                let l = self.get(n)?;
                let x = self.to_ptr_int(&l, w);
                let pw = self.legal.ptr_bits;
                let bytes = if size == 1 {
                    x
                } else {
                    let s = self.cint(int(pw), i128::from(size));
                    self.op2(crate::map_target!(llvm::MulOp), x, s)
                };
                self.alloca1(bytes, i8t(), align as i64)
            }
        };
        self.set(r, vec![p]);
        Ok(())
    }

    // ---- calls and branches ----

    /// Whether a value of `t` is a scalar of two registers (`Legal::pairs`).
    fn pair(&self, t: &Type<'_>) -> Result<bool, Error> {
        let r = self.legal.reg_bits;
        Ok(match self.layout.shape(t)? {
            Shape::Int(w) => w > r && w <= 2 * r,
            Shape::Float(FloatKind::F64) => self.legal.soft_float && r == 32,
            _ => false,
        })
    }

    /// The argument words a leaf takes (a `double` of a 32-bit target two).
    fn words(&self, t: &Type<'_>) -> u32 {
        match t {
            Type::Float(FloatKind::F64) => 64u32.div_ceil(self.legal.reg_bits),
            _ => 1,
        }
    }

    fn call_op(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        let Some(call) = self.body[op].typed::<llvm::CallOp>() else { return Err(Error("an llvm.call that is not one".into())) };
        // the fixed operands (the callee's address first when indirect); the rest are variadic
        let indirect = usize::from(call.callee.is_none());
        let nfixed = match &call.var_callee_type {
            Some(Attribute::Type(ft)) => match LlvmType::try_from(ft) {
                Ok(LlvmType::Func { params, .. }) => params.len() + indirect,
                _ => ins.len(),
            },
            _ => ins.len(),
        };
        let attrs = abi::Attrs::list(call.arg_attrs.as_ref());
        let mut args = Vec::new();
        let mut abis = Vec::new();
        let (mut words, mut fixed_leaves) = (0, 0);
        for (i, &v) in ins.iter().enumerate() {
            let t = self.ty(v);
            if i < indirect {
                args.extend(self.get(v)?);
                if i + 1 == nfixed {
                    fixed_leaves = args.len();
                }
                continue;
            }
            let pad = match self.legal.pairs {
                super::Pairs::All => true,
                super::Pairs::Variadic => i >= nfixed,
                super::Pairs::None => false,
            };
            if pad && self.pair(&t)? && words % 2 == 1 {
                let z = self.cint(int(self.legal.reg_bits), 0);
                args.push(z);
                abis.push(ArgAbi { group: 1000 + i as u32, size: self.legal.reg_bits / 8, align: self.legal.reg_bits / 8, flags: 0 });
                words += 1;
            }
            let before = args.len();
            let a = attrs.get(i - indirect).cloned().unwrap_or_default();
            self.pass(v, &t, &a, i as u32, &mut args, &mut abis)?;
            for k in before..args.len() {
                words += self.words(&self.ty(args[k]));
            }
            if i + 1 == nfixed {
                fixed_leaves = args.len();
            }
        }
        let mut rets: Vec<T> = Vec::new();
        for &r in &outs {
            let t = self.ty(r);
            rets.extend(self.packed_types(&t)?);
        }
        let Some(call) = self.body[op].typed::<llvm::CallOp>() else { return Err(Error("an llvm.call that is not one".into())) };
        let mut call = call.clone();
        // `legal.args` / `legal.fixed`: the ABI of each argument word and how many are fixed, for the call's lowering
        call.attrs.push(NamedAttr { name: "legal.args".into(), value: Some(Attribute::dense_i64(&abis.iter().map(|a| a.encode()).collect::<Vec<_>>())) });
        if let Some(Attribute::Type(ft)) = &call.var_callee_type
            && let Ok(LlvmType::Func { params, .. }) = LlvmType::try_from(ft)
        {
            let fixed = if params.is_empty() && indirect == 0 { 0 } else { fixed_leaves };
            call.attrs.push(NamedAttr { name: "legal.fixed".into(), value: Some(int_attr(fixed as i64, 32)) });
        }
        call.callee_operands_ty = args.iter().map(|a| self.ty(*a)).collect();
        call.callee_operands = args.clone();
        call.op_bundle_operands = Vec::new();
        call.op_bundle_operands_ty = Vec::new();
        call.op_bundle_sizes = dense(&[]);
        call.arg_attrs = None;
        call.res_attrs = None;
        call.result = rets;
        let n = self.put(alloc::boxed::Box::new(call));
        let results: Vec<V> = self.body[n].results.iter().copied().collect();
        let mut at = 0;
        for &r in &outs {
            let t = self.ty(r);
            let k = self.packed_types(&t)?.len();
            let leaves = self.unpack(&t, &results[at..at + k])?;
            self.set(r, leaves);
            at += k;
        }
        Ok(())
    }

    fn cond_br(&mut self, op: OpId, nt: usize, nf: usize) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let succ: Vec<BlockId> = self.body[op].successors().iter().copied().collect();
        let c = self.get(ins[0])?[0];
        let mut t = Vec::new();
        for &v in &ins[1..1 + nt] {
            t.extend(self.get(v)?);
        }
        let mut f = Vec::new();
        for &v in &ins[1 + nt..1 + nt + nf] {
            f.extend(self.get(v)?);
        }
        let (bt, bf) = (self.target(succ[0])?, self.target(succ[1])?);
        self.cond_br1(c, bt, t, bf, f);
        Ok(())
    }

    /// Compares and branches, one case after another.
    fn switch(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let succ: Vec<BlockId> = self.body[op].successors().iter().copied().collect();
        let Some(sw) = self.body[op].typed::<llvm::SwitchOp>() else { return Err(Error("not a switch".into())) };
        let nd = sw.default_operands.len();
        let values: Vec<i128> = match &sw.case_values {
            Some(a) => numbers(a).iter().map(|s| parse_int(s).ok_or_else(|| Error(format!("bad case {s}")))).collect::<Result<_, _>>()?,
            None => Vec::new(),
        };
        let counts: Vec<usize> = numbers(&sw.case_operand_segments).iter().filter_map(|s| s.parse().ok()).collect();
        let counts = if counts.is_empty() { vec![0; values.len()] } else { counts };
        let x = ins[0];
        let t = self.ty(x);
        let xv = self.get(x)?;
        let mut def_args = Vec::new();
        for &v in &ins[1..1 + nd] {
            def_args.extend(self.get(v)?);
        }
        let mut at = 1 + nd;
        for (k, &val) in values.iter().enumerate() {
            let n = counts.get(k).copied().unwrap_or(0);
            let mut args = Vec::new();
            for &v in &ins[at..at + n] {
                args.extend(self.get(v)?);
            }
            at += n;
            let cv = self.consts(&t, val as u128)?;
            let c = self.icmp(EQ, &t, &xv, &cv)?[0];
            let to = self.target(succ[k + 1])?;
            let next = self.body.add_block(self.region, &[]);
            self.cond_br1(c, to, args, next, Vec::new());
            self.cur = next;
        }
        let d = self.target(succ[0])?;
        self.br(d, def_args);
        Ok(())
    }

    // ---- atomics and va_arg ----

    fn atomicrmw(&mut self, op: OpId, bin: i64, ordering: i64) -> Result<(), Error> {
        let (p, x) = (self.body[op].operands()[0], self.body[op].operands()[1]);
        let r = self.body[op].results[0];
        let t = self.ty(x);
        let n = self.layout.size(&t)?;
        let f = match bin {
            0 => "exchange",
            1 => "fetch_add",
            2 => "fetch_sub",
            3 => "fetch_and",
            4 => "fetch_nand",
            5 => "fetch_or",
            6 => "fetch_xor",
            b => return Err(Error(format!("atomicrmw operation {b}"))),
        };
        let it = int((n * 8) as u32);
        let p = self.get(p)?[0];
        let mut args = vec![p];
        let xv = self.get(x)?;
        args.extend(self.bitcast_int(&t, &it, &xv)?);
        args.push(self.cint(int(32), i128::from(c_order(ordering))));
        let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
        let res = self.call(&format!("__atomic_{f}_{n}"), &args, &rt);
        let v = self.bitcast_int(&it, &t, &res)?;
        self.set(r, v);
        Ok(())
    }

    fn cmpxchg(&mut self, op: OpId, success: i64, failure: i64) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let r = self.body[op].results[0];
        let t = self.ty(ins[1]);
        let n = self.layout.size(&t)?;
        let it = int((n * 8) as u32);
        let p = self.get(ins[0])?[0];
        let tmp = self.slot(n, n);
        let cmp = self.get(ins[1])?;
        self.store_leaves(&t, &cmp, tmp)?;
        let nv = self.get(ins[2])?;
        let mut args = vec![p, tmp];
        args.extend(self.bitcast_int(&t, &it, &nv)?);
        args.push(self.cint(int(32), i128::from(c_order(success))));
        args.push(self.cint(int(32), i128::from(c_order(failure))));
        let ok = self.call(&format!("__atomic_compare_exchange_{n}"), &args, &[int(8)])[0];
        let z = self.cint(int(8), 0);
        let ok = self.icmp1(NE, ok, z);
        let mut old = self.load_leaves(&t, tmp)?;
        old.push(ok);
        self.set(r, old);
        Ok(())
    }

    fn va_arg(&mut self, op: OpId) -> Result<(), Error> {
        let VaList::Pointer { slot, max_align } = self.legal.va_list else {
            return Err(Error("va_arg on a target whose va_list is a struct".into()));
        };
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let ap = self.get(self.body[op].operands()[0])?[0];
        let mut p = self.load1(ap, ptr());
        let align = self.layout.align(&t)?.min(max_align);
        if align > slot {
            let pw = self.legal.ptr_bits;
            let i = self.llvm(crate::map_target!(llvm::PtrToIntOp), &[p], int(pw));
            let a = self.cint(int(pw), i128::from(align - 1));
            let i = self.op2(crate::map_target!(llvm::AddOp), i, a);
            let m = self.cint(int(pw), -i128::from(align));
            let i = self.op2(crate::map_target!(llvm::AndOp), i, m);
            p = self.llvm(crate::map_target!(llvm::IntToPtrOp), &[i], ptr());
        }
        let v = self.load_leaves(&t, p)?;
        let size = self.layout.size(&t)?.div_ceil(slot) * slot;
        let np = self.at(p, size);
        self.store1(np, ap);
        self.set(r, v);
        Ok(())
    }

    // ---- intrinsics ----

    fn intrinsic(&mut self, op: OpId, name: &str) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        let base = name.strip_prefix("llvm.").unwrap_or(name);
        let head = base.split('.').next().unwrap_or("");
        let mut args: Vec<Vec<V>> = Vec::new();
        for &v in &ins {
            args.push(self.get(v)?);
        }
        let res_t = outs.first().map(|&r| self.ty(r));
        let result: Option<Vec<V>> = match head {
            "lifetime" | "assume" | "dbg" | "prefetch" | "va_end" | "sideeffect" | "invariant" | "donothing" => None,
            "experimental" if base.starts_with("experimental.noalias") => None,
            "expect" => Some(args[0].clone()),
            "is" if base.starts_with("is.constant") => Some(vec![self.cint(int(1), 0)]),
            "objectsize" => {
                let min = self.const_of(ins[1]).unwrap_or(0);
                let t = res_t.clone().unwrap_or(int(64));
                Some(self.consts(&t, if min != 0 { 0 } else { u128::MAX })?)
            }
            "memcpy" | "memmove" | "memset" => {
                let len = args[2][0];
                let len = {
                    let w = self.width(&self.ty(len))?;
                    let p = self.legal.ptr_bits;
                    if w > p { self.llvm(crate::map_target!(llvm::TruncOp), &[len], int(p)) } else if w < p { self.llvm(crate::map_target!(llvm::ZExtOp), &[len], int(p)) } else { len }
                };
                let x = if head == "memset" { self.llvm(crate::map_target!(llvm::ZExtOp), &[args[1][0]], int(32)) } else { args[1][0] };
                self.call(head, &[args[0][0], x, len], &[]);
                None
            }
            "va_start" => {
                let arg_list = args[0][0];
                let arg_list_ty = self.ty(arg_list);
                self.put(alloc::boxed::Box::new(llvm::VaStartOp { arg_list, arg_list_ty, ..Default::default() }));
                None
            }
            "va_copy" => {
                match self.legal.va_list {
                    VaList::Pointer { .. } => {
                        let x = self.load1(args[1][0], ptr());
                        self.store1(x, args[0][0]);
                    }
                    VaList::Struct { size } => {
                        let n = self.cint(int(self.legal.ptr_bits), i128::from(size));
                        self.call("memcpy", &[args[0][0], args[1][0], n], &[]);
                    }
                }
                None
            }
            "stacksave" => Some(vec![self.val(alloc::boxed::Box::new(llvm::StackSaveOp { res: ptr(), ..Default::default() }))]),
            "stackrestore" => {
                let p = args[0][0];
                let ptr_ty = self.ty(p);
                self.put(alloc::boxed::Box::new(llvm::StackRestoreOp { ptr: p, ptr_ty, ..Default::default() }));
                None
            }
            "threadlocal" => Some(args[0].clone()),
            "trap" | "debugtrap" | "ubsantrap" => {
                self.call("abort", &[], &[]);
                None
            }
            "fmuladd" => {
                let t = res_t.clone().ok_or_else(|| Error("fmuladd without a result".into()))?;
                let scalar = matches!(self.shape(&t)?, Shape::Float(FloatKind::F32 | FloatKind::F64)) && args.iter().all(|a| a.len() == 1);
                if self.legal.fma && !self.legal.soft_float && scalar {
                    let fused = llvm::FMulAddOp { a: args[0][0], b: args[1][0], c: args[2][0], res: t, ..Default::default() };
                    Some(vec![self.val(alloc::boxed::Box::new(fused))])
                } else {
                    let m = self.bin(Bin::FMul, &t, &args[0], &args[1])?;
                    Some(self.bin(Bin::FAdd, &t, &m, &args[2])?)
                }
            }
            "abs" | "smin" | "smax" | "umin" | "umax" => {
                let t = self.ty(ins[0]);
                Some(self.minmax(head, &t, &args[0], args.get(1).map(Vec::as_slice))?)
            }
            "ctpop" | "ctlz" | "cttz" | "bswap" => {
                let t = self.ty(ins[0]);
                let poison = ins.get(1).and_then(|&v| self.const_of(v)).unwrap_or(0) != 0;
                Some(self.bits_op(head, &t, &args[0], poison)?)
            }
            "fshl" | "fshr" => {
                let t = self.ty(ins[0]);
                Some(self.funnel(head == "fshl", &t, &args[0], &args[1], &args[2])?)
            }
            "sadd" | "uadd" | "ssub" | "usub" | "smul" | "umul" if base.contains("with.overflow") => {
                let t = self.ty(ins[0]);
                Some(self.overflow(head, &t, &args[0], &args[1])?)
            }
            "sadd" | "uadd" | "ssub" | "usub" if base.contains(".sat") => {
                let t = self.ty(ins[0]);
                Some(self.saturate(head, &t, &args[0], &args[1])?)
            }
            "vector" if base.starts_with("vector.reduce.add") => {
                let t = res_t.clone().ok_or_else(|| Error("a reduction without a result".into()))?;
                Some(self.sum(&t, &args[0], false)?)
            }
            "vector" if base.starts_with("vector.reduce.") => {
                let t = res_t.clone().ok_or_else(|| Error("a reduction without a result".into()))?;
                let kind = base["vector.reduce.".len()..].split('.').next().unwrap_or("");
                Some(self.reduce(kind, &t, &args).map_err(|e| Error(format!("{name}: {}", e.0)))?)
            }
            "aarch64" if base.starts_with("aarch64.neon.saddv") || base.starts_with("aarch64.neon.uaddv") => {
                let t = res_t.clone().ok_or_else(|| Error("a reduction without a result".into()))?;
                Some(self.sum(&t, &args[0], base.starts_with("aarch64.neon.saddv"))?)
            }
            "eh" => return Err(Error(format!("{name}: exceptions are not supported yet"))),
            _ if hw_math(head).is_some() && self.legal.hw_math && !self.legal.soft_float && res_t.as_ref().is_some_and(|t| matches!(self.shape(t), Ok(Shape::Float(FloatKind::F32 | FloatKind::F64)))) && args.iter().all(|a| a.len() == 1) => {
                let (Some((arity, make)), Some(t)) = (hw_math(head), res_t.clone()) else { unreachable!("checked above") };
                if args.len() != arity {
                    return Err(Error(format!("{name}: {} arguments, not {arity}", args.len())));
                }
                let x: Vec<V> = args.iter().map(|a| a[0]).collect();
                Some(vec![self.val(make(&x, t))])
            }
            _ => match libm(head) {
                Some(f) => {
                    let t = res_t.clone().ok_or_else(|| Error(format!("{name} without a result")))?;
                    Some(self.libm(f, &t, &args)?)
                }
                None => return Err(Error(format!("the intrinsic {name} is not supported"))),
            },
        };
        if let (Some(v), Some(&r)) = (result, outs.first()) {
            self.set(r, v);
        }
        Ok(())
    }

    fn libm(&mut self, f: &str, t: &T, args: &[Vec<V>]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = self.count(&e)?;
            let mut out = Vec::new();
            for i in 0..n {
                let lane: Vec<Vec<V>> = args.iter().map(|a| a[i * k..(i + 1) * k].to_vec()).collect();
                out.extend(self.libm(f, &e, &lane)?);
            }
            return Ok(out);
        }
        let Shape::Float(k) = self.shape(t)? else { return Err(Error(format!("{f} of {t}"))) };
        let name = if k == FloatKind::F32 { format!("{f}f") } else { String::from(f) };
        let flat: Vec<V> = args.iter().flatten().copied().collect();
        let rt: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
        Ok(self.call(&name, &flat, &rt))
    }

    fn minmax(&mut self, f: &str, t: &T, a: &[V], b: Option<&[V]>) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.minmax(f, &e, &a[i * k..(i + 1) * k], b.map(|b| &b[i * k..(i + 1) * k]))?);
            }
            return Ok(out);
        }
        if f == "abs" {
            let z = self.zeros(t)?;
            let neg = self.bin(Bin::Sub, t, &z, a)?;
            let c = self.icmp(SLT, t, a, &z)?[0];
            return Ok(self.sel(c, &neg, a));
        }
        let b = b.ok_or_else(|| Error(format!("{f} needs two operands")))?;
        let p = match f {
            "smin" => SLT,
            "smax" => SGT,
            "umin" => ULT,
            _ => 8,
        };
        let c = self.icmp(p, t, a, b)?[0];
        Ok(self.sel(c, a, b))
    }

    fn bits_op(&mut self, f: &str, t: &T, a: &[V], zero_poison: bool) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.bits_op(f, &e, &a[i * k..(i + 1) * k], zero_poison)?);
            }
            return Ok(out);
        }
        let w = self.width(t)?;
        // libgcc of a 64-bit target has only the `di2` ones: a narrower operand widened to them
        let (ew, suffix) = match w {
            ..=32 if self.legal.reg_bits == 32 => (32, "si2"),
            ..=64 => (64, "di2"),
            _ => return Err(Error(format!("{f} of i{w}"))),
        };
        let mut x = self.resize(w, ew, false, a);
        if f == "cttz" && w < ew {
            let bit = self.consts(&int(ew), 1u128 << w)?;
            x = self.wide_or_bin(Bin::Or, ew, &x, &bit)?;
        }
        let r = match f {
            "bswap" => {
                let rt: Vec<T> = self.leaves(&int(ew))?.into_iter().map(|(t, _)| t).collect();
                let r = self.call(&format!("__bswap{suffix}"), &x, &rt);
                let r = if w < ew {
                    let s = self.consts(&int(ew), u128::from(ew - w))?;
                    self.wide_or_bin(Bin::LShr, ew, &r, &s)?
                } else {
                    r
                };
                return Ok(self.resize(ew, w, false, &r));
            }
            "ctpop" => self.call(&format!("__popcount{suffix}"), &x, &[int(32)])[0],
            "ctlz" => {
                let r = self.call(&format!("__clz{suffix}"), &x, &[int(32)])[0];
                if w < ew {
                    let d = self.cint(int(32), i128::from(ew - w));
                    self.op2(crate::map_target!(llvm::SubOp), r, d)
                } else {
                    r
                }
            }
            _ => self.call(&format!("__ctz{suffix}"), &x, &[int(32)])[0],
        };
        let r = if (f == "ctlz" || (f == "cttz" && w == ew)) && !zero_poison {
            let z = self.zeros(t)?;
            let c = self.icmp(EQ, t, a, &z)?[0];
            let ww = self.cint(int(32), i128::from(w));
            self.sel1(c, ww, r)
        } else {
            r
        };
        Ok(self.resize(32, w, false, &[r]))
    }

    /// `bin` on an integer of `w` bits, wide or not.
    fn wide_or_bin(&mut self, bin: Bin, w: u32, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        self.bin(bin, &int(w), a, b)
    }

    fn funnel(&mut self, left: bool, t: &T, a: &[V], b: &[V], c: &[V]) -> Result<Vec<V>, Error> {
        let w = self.width(t)?;
        let wv = self.consts(t, u128::from(w))?;
        let n = self.bin(Bin::URem, t, c, &wv)?;
        let rest = self.bin(Bin::Sub, t, &wv, &n)?;
        let (sl, sr) = if left { (n.clone(), rest) } else { (rest, n.clone()) };
        let hi = self.bin(Bin::Shl, t, a, &sl)?;
        let lo = self.bin(Bin::LShr, t, b, &sr)?;
        let r = self.bin(Bin::Or, t, &hi, &lo)?;
        let z = self.zeros(t)?;
        let c0 = self.icmp(EQ, t, &n, &z)?[0];
        Ok(self.sel(c0, if left { a } else { b }, &r))
    }

    fn overflow(&mut self, f: &str, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let z = self.zeros(t)?;
        let (r, ov) = match f {
            "uadd" => {
                let r = self.bin(Bin::Add, t, a, b)?;
                let ov = self.icmp(ULT, t, &r, a)?[0];
                (r, ov)
            }
            "usub" => {
                let r = self.bin(Bin::Sub, t, a, b)?;
                let ov = self.icmp(ULT, t, a, b)?[0];
                (r, ov)
            }
            "sadd" | "ssub" => {
                let add = f == "sadd";
                let r = self.bin(if add { Bin::Add } else { Bin::Sub }, t, a, b)?;
                let ar = self.bin(Bin::Xor, t, a, &r)?;
                let other = if add { self.bin(Bin::Xor, t, b, &r)? } else { self.bin(Bin::Xor, t, a, b)? };
                let both = self.bin(Bin::And, t, &ar, &other)?;
                let ov = self.icmp(SLT, t, &both, &z)?[0];
                (r, ov)
            }
            "umul" | "smul" => {
                let r = self.bin(Bin::Mul, t, a, b)?;
                let nz = self.icmp(NE, t, a, &z)?[0];
                let one = self.consts(t, 1)?;
                let safe = self.sel(nz, a, &one);
                let q = self.bin(if f == "umul" { Bin::UDiv } else { Bin::SDiv }, t, &r, &safe)?;
                let mut bad = self.icmp(NE, t, &q, b)?[0];
                if f == "smul" {
                    let w = self.width(t)?;
                    let m1 = self.consts(t, u128::MAX)?;
                    let min = self.consts(t, 1u128 << (w - 1))?;
                    let am = self.icmp(EQ, t, a, &m1)?[0];
                    let bm = self.icmp(EQ, t, b, &min)?[0];
                    let both = self.op2(crate::map_target!(llvm::AndOp), am, bm);
                    bad = self.op2(crate::map_target!(llvm::OrOp), bad, both);
                }
                let ov = self.op2(crate::map_target!(llvm::AndOp), nz, bad);
                (r, ov)
            }
            _ => return Err(Error(format!("{f}.with.overflow"))),
        };
        let mut out = r;
        out.push(ov);
        Ok(out)
    }

    fn saturate(&mut self, f: &str, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let mut o = self.overflow(f, t, a, b)?;
        let ov = o.pop().ok_or_else(|| Error("no overflow bit".into()))?;
        let w = self.width(t)?;
        let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
        let sat = match f {
            "uadd" => self.consts(t, mask)?,
            "usub" => self.zeros(t)?,
            _ => {
                let max = self.consts(t, mask >> 1)?;
                let min = self.consts(t, 1u128 << (w - 1))?;
                let z = self.zeros(t)?;
                let neg = self.icmp(SLT, t, a, &z)?[0];
                self.sel(neg, &min, &max)
            }
        };
        Ok(self.sel(ov, &sat, &o))
    }

    /// `vector.reduce.<kind>` of the lanes of the vector: the integer ones folded lane by lane,
    /// `fadd`/`fmul` in order from their start value (`args[0]`), which is right whatever the
    /// reassoc flag says
    fn reduce(&mut self, kind: &str, t: &T, args: &[Vec<V>]) -> Result<Vec<V>, Error> {
        let (start, lanes) = match kind {
            "fadd" | "fmul" => (Some(args[0].clone()), &args[1]),
            _ => (None, &args[0]),
        };
        let mut lanes = lanes.iter().map(|l| alloc::vec![*l]);
        let Some(mut acc) = start.or_else(|| lanes.next()) else { return Err(Error("a reduction of no lanes".into())) };
        for x in lanes {
            acc = match kind {
                "and" => self.bin(Bin::And, t, &acc, &x)?,
                "or" => self.bin(Bin::Or, t, &acc, &x)?,
                "xor" => self.bin(Bin::Xor, t, &acc, &x)?,
                "mul" => self.bin(Bin::Mul, t, &acc, &x)?,
                "fadd" => self.bin(Bin::FAdd, t, &acc, &x)?,
                "fmul" => self.bin(Bin::FMul, t, &acc, &x)?,
                "smin" | "smax" | "umin" | "umax" => self.minmax(kind, t, &acc, Some(&x))?,
                _ => return Err(Error(format!("the reduction `{kind}` is not supported"))),
            };
        }
        Ok(acc)
    }

    /// The lanes of the vector `a` added, each extended to `t` first.
    fn sum(&mut self, t: &T, a: &[V], signed: bool) -> Result<Vec<V>, Error> {
        let w = self.width(t)?;
        let mut acc: Option<Vec<V>> = None;
        for &lane in a {
            let lw = self.width(&self.ty(lane))?;
            let x = self.resize(lw, w, signed, &[lane]);
            acc = Some(match acc {
                None => x,
                Some(s) => self.bin(Bin::Add, t, &s, &x)?,
            });
        }
        acc.ok_or_else(|| Error("a reduction of no lanes".into()))
    }
}

/// The integers of an array attribute (`position`, `mask`, `rawConstantIndices`)
fn positions(a: &Attribute<'_>) -> Result<Vec<i64>, Error> {
    numbers(a).iter().map(|s| parse_int(s).map(|v| v as i64).ok_or_else(|| Error(format!("bad index {s}")))).collect()
}

/// `sf` / `df`: a libcall's name for a float type.
fn fsuffix(k: FloatKind) -> &'static str {
    if k == FloatKind::F32 { "sf" } else { "df" }
}

/// An llvm float op made of its arguments and its result type
type MakeMath = for<'a> fn(&[V], Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;

/// The float intrinsics a target with [`Legal::hw_math`] keeps as llvm ops (for scalar `f32` and
/// `f64`), by their arity and op.
fn hw_math(head: &str) -> Option<(usize, MakeMath)> {
    let make: (usize, MakeMath) = match head {
        "sqrt" => (1, |x, res| alloc::boxed::Box::new(llvm::SqrtOp { in_: x[0], res, ..Default::default() })),
        "fabs" => (1, |x, res| alloc::boxed::Box::new(llvm::FAbsOp { in_: x[0], res, ..Default::default() })),
        "floor" => (1, |x, res| alloc::boxed::Box::new(llvm::FFloorOp { in_: x[0], res, ..Default::default() })),
        "ceil" => (1, |x, res| alloc::boxed::Box::new(llvm::FCeilOp { in_: x[0], res, ..Default::default() })),
        "trunc" => (1, |x, res| alloc::boxed::Box::new(llvm::FTruncOp { in_: x[0], res, ..Default::default() })),
        "round" => (1, |x, res| alloc::boxed::Box::new(llvm::RoundOp { in_: x[0], res, ..Default::default() })),
        "rint" => (1, |x, res| alloc::boxed::Box::new(llvm::RintOp { in_: x[0], res, ..Default::default() })),
        "minnum" => (2, |x, res| alloc::boxed::Box::new(llvm::MinNumOp { a: x[0], b: x[1], res, ..Default::default() })),
        "maxnum" => (2, |x, res| alloc::boxed::Box::new(llvm::MaxNumOp { a: x[0], b: x[1], res, ..Default::default() })),
        _ => return None,
    };
    Some(make)
}

/// The libm function of an intrinsic (`llvm.sqrt` is `sqrt`, `llvm.minnum` is `fmin`).
fn libm(head: &str) -> Option<&'static str> {
    Some(match head {
        "sqrt" => "sqrt",
        "sin" => "sin",
        "cos" => "cos",
        "tan" => "tan",
        "asin" => "asin",
        "acos" => "acos",
        "atan" => "atan",
        "atan2" => "atan2",
        "sinh" => "sinh",
        "cosh" => "cosh",
        "tanh" => "tanh",
        "exp" => "exp",
        "exp2" => "exp2",
        "exp10" => "exp10",
        "log" => "log",
        "log2" => "log2",
        "log10" => "log10",
        "pow" => "pow",
        "floor" => "floor",
        "ceil" => "ceil",
        "trunc" => "trunc",
        "round" => "round",
        "roundeven" => "roundeven",
        "rint" => "rint",
        "nearbyint" => "nearbyint",
        "fabs" => "fabs",
        "copysign" => "copysign",
        "minnum" | "minimum" | "minimumnum" => "fmin",
        "maxnum" | "maximum" | "maximumnum" => "fmax",
        "fma" => "fma",
        _ => return None,
    })
}

/// An MLIR string literal's bytes (`\0A` and the like decoded).
pub(super) fn unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'\\' => {
                    out.push(b'\\');
                    i += 2;
                }
                b'"' => {
                    out.push(b'"');
                    i += 2;
                }
                b'n' => {
                    out.push(b'\n');
                    i += 2;
                }
                b't' => {
                    out.push(b'\t');
                    i += 2;
                }
                _ if i + 2 < b.len() => {
                    let h = core::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                    match h {
                        Some(v) => {
                            out.push(v);
                            i += 3;
                        }
                        None => {
                            out.push(b[i]);
                            i += 1;
                        }
                    }
                }
                _ => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// The blocks reachable from `entry`, in reverse post-order.
fn rpo(body: &Body<'_>, entry: BlockId) -> Vec<BlockId> {
    let mut seen = alloc::collections::BTreeSet::new();
    let mut post = Vec::new();
    let mut stack: Vec<(BlockId, usize)> = vec![(entry, 0)];
    seen.insert(entry);
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let succ: Vec<BlockId> = body.last_op(b).map(|t| body[t].successors().iter().copied().collect()).unwrap_or_default();
        if *i < succ.len() {
            let s = succ[*i];
            *i += 1;
            if seen.insert(s) {
                stack.push((s, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    post.reverse();
    post
}


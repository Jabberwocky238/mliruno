//! What an intrinsic's lowering builds with: the call's operands and types, the target, and
//! instructions made before the call; [`Expand::finish`] puts them in place of the call.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::codegen::Legal;
use super::Lowering;
use crate::ir::{BinOp, BlockId, Call, CastOp, ConstKind, Constant, Error, Flags, FloatKind, Function, FunctionType, IPred, Inst, InstId, Op, Param, Type, Value};

/// A call being lowered.
pub struct Expand<'x> {
    func: &'x mut Function,
    block: BlockId,
    call: InstId,
    legal: &'x Legal,
    /// The call's overloaded types.
    bound: Vec<Type>,
    /// The functions the libcalls made call, to declare.
    decls: &'x mut Vec<Function>,
    /// The instructions made, in order.
    made: Vec<InstId>,
    /// What the call's result becomes.
    result: Option<Value>,
}

impl<'x> Expand<'x> {
    pub(super) fn new(func: &'x mut Function, block: BlockId, call: InstId, legal: &'x Legal, bound: Vec<Type>, decls: &'x mut Vec<Function>) -> Self {
        Self { func, block, call, legal, bound, decls, made: Vec::new(), result: None }
    }

    /// The target.
    pub fn legal(&self) -> &Legal {
        self.legal
    }

    /// The `n`th overloaded type of the call (`llvm.memcpy.p0.p0.i64`: `ptr`, `ptr`, `i64`).
    pub fn overload(&self, n: usize) -> &Type {
        &self.bound[n]
    }

    /// The number of arguments.
    pub fn arity(&self) -> usize {
        self.func.inst(self.call).call_args().len()
    }

    /// The `n`th argument.
    pub fn arg(&self, n: usize) -> Value {
        self.func.inst(self.call).args[n + 1].clone()
    }

    /// The `n`th argument's type.
    pub fn arg_type(&self, n: usize) -> Type {
        self.func.value_type(&self.arg(n))
    }

    /// The `n`th argument as an integer, when it is a constant one.
    pub fn arg_int(&self, n: usize) -> Option<u128> {
        self.arg(n).as_int()
    }

    /// The result's type (`void` when none).
    pub fn ret_type(&self) -> Type {
        self.func.inst(self.call).ty.clone()
    }

    /// An instruction before the call; its result.
    pub fn inst(&mut self, op: Op, ty: Type, args: Vec<Value>) -> Value {
        let i = self.func.new_inst(Inst { op, ty, args, name: None });
        self.made.push(i);
        Value::Inst(i)
    }

    pub fn bin(&mut self, op: BinOp, a: Value, b: Value) -> Value {
        let t = self.func.value_type(&a);
        self.inst(Op::Bin(op, Flags::default()), t, alloc::vec![a, b])
    }

    pub fn icmp(&mut self, p: IPred, a: Value, b: Value) -> Value {
        let t = match self.func.value_type(&a) {
            Type::Vector { len, scalable, .. } => Type::Vector { len, scalable, elem: Box::new(Type::I1) },
            _ => Type::I1,
        };
        self.inst(Op::ICmp(p, false), t, alloc::vec![a, b])
    }

    pub fn select(&mut self, c: Value, a: Value, b: Value) -> Value {
        let t = self.func.value_type(&a);
        self.inst(Op::Select(Default::default()), t, alloc::vec![c, a, b])
    }

    /// `v` cast to `to` (nothing when it is of that type).
    pub fn cast(&mut self, op: CastOp, v: Value, to: Type) -> Value {
        if self.func.value_type(&v) == to {
            return v;
        }
        self.inst(Op::Cast(op, Flags::default()), to, alloc::vec![v])
    }

    /// An integer `v` truncated or zero- / sign-extended to `bits`.
    pub fn resize(&mut self, v: Value, bits: u32, signed: bool) -> Value {
        let w = self.func.value_type(&v).int_bits().unwrap_or(bits);
        if w > bits {
            self.cast(CastOp::Trunc, v, Type::Int(bits))
        } else if w < bits {
            self.cast(if signed { CastOp::SExt } else { CastOp::ZExt }, v, Type::Int(bits))
        } else {
            v
        }
    }

    pub fn extract_element(&mut self, v: Value, lane: u32) -> Value {
        let t = self.func.value_type(&v).scalar().clone();
        self.inst(Op::ExtractElement, t, alloc::vec![v, Constant::int(64, u128::from(lane)).into()])
    }

    pub fn insert_element(&mut self, v: Value, e: Value, lane: u32) -> Value {
        let t = self.func.value_type(&v);
        self.inst(Op::InsertElement, t, alloc::vec![v, e, Constant::int(64, u128::from(lane)).into()])
    }

    pub fn insert_value(&mut self, agg: Value, e: Value, idx: u32) -> Value {
        let t = self.func.value_type(&agg);
        self.inst(Op::InsertValue(alloc::vec![idx]), t, alloc::vec![agg, e])
    }

    /// `{ a, b, ... }` of the type `t`, built with `insertvalue`.
    pub fn aggregate(&mut self, t: Type, fields: Vec<Value>) -> Value {
        let mut v: Value = Constant::poison(t).into();
        for (k, f) in fields.into_iter().enumerate() {
            v = self.insert_value(v, f, k as u32);
        }
        v
    }

    pub fn load(&mut self, ty: Type, ptr: Value) -> Value {
        self.inst(Op::Load { align: None, volatile: false, atomic: None }, ty, alloc::vec![ptr])
    }

    pub fn store(&mut self, v: Value, ptr: Value) {
        self.inst(Op::Store { align: None, volatile: false, atomic: None }, Type::Void, alloc::vec![v, ptr]);
    }

    /// A call of the function `name` of the result `ret` (declared, if it is not yet); its result.
    pub fn call(&mut self, name: &str, ret: Type, args: Vec<Value>) -> Value {
        let params: Vec<Type> = args.iter().map(|a| self.func.value_type(a)).collect();
        let fty = FunctionType { ret: ret.clone(), params, vararg: false };
        if !self.decls.iter().any(|d| d.name == name) {
            self.decls.push(Function {
                name: String::from(name),
                ret: ret.clone(),
                params: fty.params.iter().map(|t| Param { ty: t.clone(), attrs: Default::default(), name: None }).collect(),
                ..Function::default()
            });
        }
        let mut all = alloc::vec![Value::Const(Constant::global(name))];
        all.extend(args);
        self.inst(Op::Call(Call { fty: Type::Function(Box::new(fty)), ..Call::default() }), ret, all)
    }

    /// `f(lane...)` of each lane of the vector arguments, as a vector of `ret`: a libcall or an
    /// intrinsic of scalars on vectors.
    pub fn per_lane(&mut self, ret: &Type, args: &[Value], mut f: impl FnMut(&mut Self, Vec<Value>) -> Result<Value, Error>) -> Result<Value, Error> {
        let Type::Vector { len, scalable: false, .. } = ret else { return Err(Error(format!("{ret} is not a fixed vector"))) };
        let mut out: Value = Constant::poison(ret.clone()).into();
        for lane in 0..*len {
            let xs: Vec<Value> = args.iter().map(|a| self.extract_element(a.clone(), lane)).collect();
            let r = f(self, xs)?;
            out = self.insert_element(out, r, lane);
        }
        Ok(out)
    }

    /// `memcpy` / `memmove` / `memset` (`name`) of the call's first three arguments, the length
    /// a pointer's width, `memset`'s byte an `i32`.
    pub fn mem_libcall(&mut self, name: &str) -> Lowering {
        let ptr_bits = self.legal.ptr_bits;
        let len = self.arg(2);
        let len = self.resize(len, ptr_bits, false);
        let x = if name == "memset" {
            let b = self.arg(1);
            self.resize(b, 32, false)
        } else {
            self.arg(1)
        };
        let dst = self.arg(0);
        self.call(name, Type::PTR, alloc::vec![dst, x, len]);
        Lowering::Expanded
    }

    /// A float intrinsic as the libm function `f` (`sqrt`: `sqrtf` of a `float`, `sqrtl` of an
    /// `x86_fp80` / `fp128`), lane by lane of a vector; kept for the target when `hw` and the
    /// target has the operation ([`Legal::hw_math`]) on a scalar `float` / `double`.
    pub fn libm(&mut self, f: &str, hw: bool) -> Result<Lowering, Error> {
        let ret = self.ret_type();
        if hw && self.legal.hw_math && !self.legal.soft_float && matches!(ret, Type::Float(FloatKind::Float | FloatKind::Double)) {
            return Ok(Lowering::Keep);
        }
        let args: Vec<Value> = (0..self.arity()).map(|n| self.arg(n)).collect();
        let r = if matches!(ret, Type::Vector { .. }) {
            let elem = ret.scalar().clone();
            self.per_lane(&ret, &args, |x, xs| {
                let name = libm_name(f, &elem)?;
                Ok(x.call(&name, elem.clone(), xs))
            })?
        } else {
            let name = libm_name(f, &ret)?;
            self.call(&name, ret, args)
        };
        self.replace(r);
        Ok(Lowering::Expanded)
    }

    /// `a` or `b` as the comparison `p` of them picks (`smin`: `a <s b ? a : b`).
    pub fn pick(&mut self, p: IPred, a: Value, b: Value) -> Value {
        let c = self.icmp(p, a.clone(), b.clone());
        self.select(c, a, b)
    }

    /// The result and the overflow bit of `a op b` for `op` one of `sadd`, `uadd`, `ssub`,
    /// `usub`, `smul`, `umul`.
    pub fn overflow(&mut self, op: &str, a: Value, b: Value) -> Result<(Value, Value), Error> {
        let t = self.func.value_type(&a);
        let w = t.scalar().int_bits().ok_or_else(|| Error(format!("{op} of {t}")))?;
        let zero: Value = splat(&t, 0).into();
        Ok(match op {
            "uadd" => {
                let r = self.bin(BinOp::Add, a.clone(), b);
                let ov = self.icmp(IPred::Ult, r.clone(), a);
                (r, ov)
            }
            "usub" => {
                let r = self.bin(BinOp::Sub, a.clone(), b.clone());
                let ov = self.icmp(IPred::Ult, a, b);
                (r, ov)
            }
            "sadd" | "ssub" => {
                let add = op == "sadd";
                let r = self.bin(if add { BinOp::Add } else { BinOp::Sub }, a.clone(), b.clone());
                let ar = self.bin(BinOp::Xor, a.clone(), r.clone());
                let other = if add { self.bin(BinOp::Xor, b, r.clone()) } else { self.bin(BinOp::Xor, a, b) };
                let both = self.bin(BinOp::And, ar, other);
                let ov = self.icmp(IPred::Slt, both, zero);
                (r, ov)
            }
            "umul" | "smul" => {
                // the product divided by a non-zero `a` is `b` unless it overflowed
                let r = self.bin(BinOp::Mul, a.clone(), b.clone());
                let nz = self.icmp(IPred::Ne, a.clone(), zero);
                let safe = self.select(nz.clone(), a.clone(), splat(&t, 1).into());
                let q = self.bin(if op == "umul" { BinOp::UDiv } else { BinOp::SDiv }, r.clone(), safe);
                let mut bad = self.icmp(IPred::Ne, q, b.clone());
                if op == "smul" {
                    // -1 * MIN overflows, and MIN / -1 does too
                    let am = self.icmp(IPred::Eq, a, splat(&t, u128::MAX).into());
                    let bm = self.icmp(IPred::Eq, b, splat(&t, 1u128 << (w - 1)).into());
                    let both = self.bin(BinOp::And, am, bm);
                    bad = self.bin(BinOp::Or, bad, both);
                }
                let ov = self.bin(BinOp::And, nz, bad);
                (r, ov)
            }
            _ => return Err(Error(format!("{op}.with.overflow"))),
        })
    }

    /// `{ r, ov }` of `op.with.overflow`.
    pub fn with_overflow(&mut self, op: &str) -> Result<Lowering, Error> {
        let (a, b) = (self.arg(0), self.arg(1));
        let (r, ov) = self.overflow(op, a, b)?;
        let t = self.ret_type();
        let s = self.aggregate(t, alloc::vec![r, ov]);
        self.replace(s);
        Ok(Lowering::Expanded)
    }

    /// `op.sat`: the result, or the bound it went past.
    pub fn saturate(&mut self, op: &str) -> Result<Lowering, Error> {
        let (a, b) = (self.arg(0), self.arg(1));
        let t = self.ret_type();
        let w = t.scalar().int_bits().ok_or_else(|| Error(format!("{op}.sat of {t}")))?;
        let (r, ov) = self.overflow(op, a.clone(), b)?;
        let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
        let sat: Value = match op {
            "uadd" => splat(&t, mask).into(),
            "usub" => splat(&t, 0).into(),
            _ => {
                let neg = self.icmp(IPred::Slt, a, splat(&t, 0).into());
                self.select(neg, splat(&t, 1u128 << (w - 1)).into(), splat(&t, mask >> 1).into())
            }
        };
        let v = self.select(ov, sat, r);
        self.replace(v);
        Ok(Lowering::Expanded)
    }

    /// `vector.reduce.*` of the lanes of the vector argument `n`, folded from `start` (or its first
    /// lane) with `fold`, in order.
    pub fn reduce(&mut self, n: usize, start: Option<Value>, mut fold: impl FnMut(&mut Self, Value, Value) -> Value) -> Result<Lowering, Error> {
        let v = self.arg(n);
        let Type::Vector { len, scalable: false, .. } = self.arg_type(n) else { return Err(Error(format!("a reduction of {}", self.arg_type(n)))) };
        let mut acc = start;
        for lane in 0..len {
            let x = self.extract_element(v.clone(), lane);
            acc = Some(match acc {
                None => x,
                Some(a) => fold(self, a, x),
            });
        }
        let r = acc.ok_or_else(|| Error(String::from("a reduction of no lanes")))?;
        self.replace(r);
        Ok(Lowering::Expanded)
    }

    /// `bswap`, `ctpop`, `ctlz`, `cttz` (`f`) of the integer `a` as libgcc's routines on a
    /// register's width (`__popcountdi2`; a 32-bit target's `si2` ones for 32 bits and less), lane
    /// by lane of a vector; `zero_poison` is `ctlz` / `cttz`'s second argument.
    pub fn bit_count(&mut self, f: &str, a: Value, zero_poison: bool) -> Result<Value, Error> {
        let t = self.func.value_type(&a);
        if matches!(t, Type::Vector { .. }) {
            return self.per_lane(&t, &[a], |x, xs| x.bit_count(f, xs[0].clone(), zero_poison));
        }
        let w = t.int_bits().ok_or_else(|| Error(format!("{f} of {t}")))?;
        let (ew, suffix) = match w {
            ..=32 if self.legal.reg_bits == 32 => (32, "si2"),
            ..=64 => (64, "di2"),
            _ => return Err(Error(format!("{f} of i{w}"))),
        };
        let mut v = self.resize(a.clone(), ew, false);
        if f == "cttz" && w < ew {
            // a bit above the operand's: no more than `w` trailing zeros
            v = self.bin(BinOp::Or, v, Constant::int(ew, 1u128 << w).into());
        }
        let r = match f {
            "bswap" => {
                let r = self.call(&format!("__bswap{suffix}"), Type::Int(ew), alloc::vec![v]);
                let r = if w < ew { self.bin(BinOp::LShr, r, Constant::int(ew, u128::from(ew - w)).into()) } else { r };
                return Ok(self.resize(r, w, false));
            }
            "ctpop" => self.call(&format!("__popcount{suffix}"), Type::I32, alloc::vec![v]),
            "ctlz" => {
                let r = self.call(&format!("__clz{suffix}"), Type::I32, alloc::vec![v]);
                if w < ew { self.bin(BinOp::Sub, r, Constant::int(32, u128::from(ew - w)).into()) } else { r }
            }
            "cttz" => self.call(&format!("__ctz{suffix}"), Type::I32, alloc::vec![v]),
            _ => return Err(Error(format!("{f} is not a bit count"))),
        };
        // libgcc's `__clz` / `__ctz` of zero are undefined: the width, unless zero is poison
        let r = if (f == "ctlz" || (f == "cttz" && w == ew)) && !zero_poison {
            let z = self.icmp(IPred::Eq, a, Constant::int(w, 0).into());
            self.select(z, Constant::int(32, u128::from(w)).into(), r)
        } else {
            r
        };
        Ok(self.resize(r, w, false))
    }

    /// `fshl` (`left`) / `fshr` of the call's arguments: the shift amount modulo the width, `a`
    /// (`fshl`) or `b` (`fshr`) when it is zero.
    pub fn funnel(&mut self, left: bool) -> Result<Lowering, Error> {
        let (a, b, c) = (self.arg(0), self.arg(1), self.arg(2));
        let t = self.arg_type(0);
        let w = t.scalar().int_bits().ok_or_else(|| Error(format!("a funnel shift of {t}")))?;
        let wv: Value = splat(&t, u128::from(w)).into();
        let n = self.bin(BinOp::URem, c, wv.clone());
        let rest = self.bin(BinOp::Sub, wv, n.clone());
        let (sl, sr) = if left { (n.clone(), rest) } else { (rest, n.clone()) };
        let hi = self.bin(BinOp::Shl, a.clone(), sl);
        let lo = self.bin(BinOp::LShr, b.clone(), sr);
        let r = self.bin(BinOp::Or, hi, lo);
        let z = self.icmp(IPred::Eq, n, splat(&t, 0).into());
        let v = self.select(z, if left { a } else { b }, r);
        self.replace(v);
        Ok(Lowering::Expanded)
    }

    /// A call to an intrinsic `name` (overloaded on the types `bound`) of `args`; its result.
    pub fn intrinsic(&mut self, name: &str, ret: Type, bound: &[Type], args: Vec<Value>) -> Value {
        let mut full = String::from(name);
        for t in bound {
            full.push('.');
            full.push_str(&super::mangle(t));
        }
        self.call(&full, ret, args)
    }

    /// The call's result is `v`.
    pub fn replace(&mut self, v: Value) {
        self.result = Some(v);
    }

    /// The instructions made go in place of the call; its uses become the result. The
    /// instructions made, in order.
    pub(super) fn finish(self) -> Result<Vec<InstId>, Error> {
        let has_result = !self.func.inst(self.call).ty.is_void();
        let old = Value::Inst(self.call);
        if has_result {
            match &self.result {
                Some(v) => self.func.replace_all_uses(&old, v),
                None if self.func.users(&old).is_empty() => {}
                None => return Err(Error(String::from("its result is used but the lowering gave none"))),
            }
        }
        let insts = &mut self.func.block_mut(self.block).insts;
        let at = insts.iter().position(|&i| i == self.call).ok_or_else(|| Error(String::from("the call is not in its block")))?;
        insts.splice(at..=at, self.made.iter().copied());
        Ok(self.made)
    }
}

/// The integer `v` of the type `t`, splat over a vector.
pub fn splat(t: &Type, v: u128) -> Constant {
    match t {
        Type::Vector { elem, .. } => Constant { ty: t.clone(), kind: ConstKind::Splat(Box::new(Constant::int(elem.int_bits().unwrap_or(1), v))) },
        _ => Constant::int(t.int_bits().unwrap_or(1), v),
    }
}

/// The libm function `f` of the float type `t`: `f` of a `double`, `f` + `f` of a `float`, `f` +
/// `l` of the long doubles.
pub fn libm_name(f: &str, t: &Type) -> Result<String, Error> {
    match t {
        Type::Float(FloatKind::Double) => Ok(String::from(f)),
        Type::Float(FloatKind::Float) => Ok(format!("{f}f")),
        Type::Float(FloatKind::X86Fp80 | FloatKind::Fp128) => Ok(format!("{f}l")),
        t => Err(Error(format!("{f} of {t} has no libm function"))),
    }
}

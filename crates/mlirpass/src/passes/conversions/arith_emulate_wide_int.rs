//! `ArithEmulateWideInt`：用两半 `N` 位整数模拟 `2N` 位整数（MLIR 的 `-arith-emulate-wide-int`，
//! `EmulateWideInt.cpp`）。`i2N` 换成 `vector<2xiN>`（低半在前），`vector<...xi2N>` 换成 `vector<...x2xiN>`；
//! 函数签名、`func.call` / `func.return`、`vector.print` 与 arith 方言的 op 随之改写。
//!
//! 同上游（一次 partial conversion）：按先序逐个改写不合法的 op，操作数取改写后的值；改写中要建的宽类型 op
//! （如 max/min 的比较与选择、sitofp 的取绝对值）就地展开，位置与上游“先建再转换”相同。别的 op 用到改写过的值时
//! 插 `builtin.unrealized_conversion_cast`。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, ShapedKind, Signedness, Ty, TypeData, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};
use mlirformat::dialects::arith::{self, CmpFPredicate, CmpIPredicate};
use mlirformat::dialects::{builtin, func, memref, vector};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// 模拟宽整数
pub struct ArithEmulateWideInt {
    behaviors: Behaviors,
    widest: u32,
    /// memref 版（`-memref-emulate-wide-int`）：再转 memref 的元素类型与 `memref.alloc` / `load` / `store`，不转函数签名
    memref: bool,
}

impl ArithEmulateWideInt {
    /// `widest`：目标支持的最宽整数位数（2 的幂，至少 2）
    pub fn new(widest: u32) -> Self {
        Self { behaviors: Behaviors::upstream(), widest, memref: false }
    }

    /// memref 版（MLIR 的 `-memref-emulate-wide-int`，`MemRef/Transforms/EmulateWideInt.cpp`）
    pub fn memref(widest: u32) -> Self {
        Self { behaviors: Behaviors::upstream(), widest, memref: true }
    }
}

impl Default for ArithEmulateWideInt {
    fn default() -> Self {
        Self::new(32)
    }
}

impl Pass for ArithEmulateWideInt {
    fn name(&self) -> &str {
        if self.memref { "memref-emulate-wide-int" } else { "arith-emulate-wide-int" }
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if !self.widest.is_power_of_two() || self.widest < 2 {
            return Err(PassError::new(self.name(), "widest-int-supported must be a power of two, at least 2"));
        }
        let ops: Vec<OpId> = ssa.op(op).preorder().collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut e = Emu { rw: &mut rw, w: self.widest, memref: self.memref, at: At::Before(op), map: BTreeMap::new(), orig: BTreeMap::new() };
        let mut done: Vec<OpId> = Vec::new();
        for o in ops {
            if !e.rw.ssa().op(o).exists() {
                continue;
            }
            if !self.memref && e.rw.ssa().op(o).is::<func::FuncOp>() {
                e.signature(o).map_err(|m| PassError::new(self.name(), m).at(o))?;
                continue;
            }
            if !e.illegal(o) {
                continue;
            }
            e.at = At::Before(o);
            let name = String::from(e.rw.ssa().op(o).name());
            match e.convert(o) {
                Some(Done::Replace(vs)) => {
                    let results = e.rw.ssa().op(o).results().to_vec();
                    for (r, v) in results.into_iter().zip(vs) {
                        e.map.insert(r, v);
                    }
                    done.push(o);
                }
                Some(Done::Updated) => {}
                None => return Err(PassError::new(self.name(), alloc::format!("failed to legalize operation '{name}' that was explicitly marked illegal")).at(o)),
            }
        }
        e.finish(&done);
        Ok(())
    }
}

/// 改写的结果
enum Done {
    /// 换成这些值，原 op 最后删掉
    Replace(Vec<ValueId>),
    /// 原地改好了
    Updated,
}

fn int_ty(w: u32) -> Ty {
    TypeData::Integer { signedness: Signedness::Signless, width: w }
}

/// 向量的形状（不是向量时 `None`）
fn vshape(t: Ty) -> Option<Vec<i64>> {
    match t {
        TypeData::Shaped(s) if s.kind == ShapedKind::Vector => t.dims(),
        _ => None,
    }
}

/// 与 `t` 同形状的 `i1`
fn i1_like(t: Ty) -> Ty {
    match vshape(t) {
        Some(s) => Type::vector(&s, &[], Ty::I1),
        None => Ty::I1,
    }
}

/// 两半中的一半的类型：`vector<2xiN>` → `iN`，`vector<...x2xiN>` → `vector<...x1xiN>`（上游 `reduceInnermostDim`）
fn half_ty(t: Ty) -> Ty {
    let s = vshape(t).unwrap_or_default();
    let elem = t.element_type().owned();
    if s.len() <= 1 {
        return elem;
    }
    let mut n = s;
    if let Some(l) = n.last_mut() {
        *l = 1;
    }
    Type::vector(&n, &[], elem)
}

struct Emu<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    w: u32,
    memref: bool,
    at: At,
    /// 旧值 → 改写后的值
    map: BTreeMap<ValueId, ValueId>,
    /// 原地改了类型的块参数的原类型
    orig: BTreeMap<ValueId, Ty>,
}

impl Emu<'_, '_, '_> {
    /// 类型转换（上游 `WideIntEmulationConverter`）；转不了时 `None`
    fn conv(&self, t: Ty) -> Option<Ty> {
        match t {
            TypeData::Integer { width, .. } => {
                if *width <= self.w {
                    Some(t.owned())
                } else if *width == 2 * self.w {
                    Some(Type::vector(&[2], &[], int_ty(self.w)))
                } else {
                    None
                }
            }
            TypeData::Shaped(s) if s.kind == ShapedKind::MemRef && self.memref => {
                let TypeData::Integer { width, .. } = &*s.elem else { return Some(t.owned()) };
                if *width <= self.w {
                    return Some(t.owned());
                }
                let e = self.conv(&s.elem)?;
                Some(t.owned().with_element(e))
            }
            TypeData::Shaped(s) if s.kind == ShapedKind::Vector => {
                let TypeData::Integer { width, .. } = &*s.elem else { return Some(t.owned()) };
                if *width <= self.w {
                    return Some(t.owned());
                }
                if *width != 2 * self.w {
                    return None;
                }
                let mut shape = t.dims()?;
                shape.push(2);
                Some(Type::vector(&shape, &[], int_ty(self.w)))
            }
            TypeData::Function(f) => {
                let mut g = (**f).clone();
                g.inputs = f.inputs.iter().map(|x| self.conv(x)).collect::<Option<_>>()?;
                g.results = f.results.iter().map(|x| self.conv(x)).collect::<Option<_>>()?;
                Some(TypeData::Function(alloc::boxed::Box::new(g)).owned())
            }
            _ => Some(t.owned()),
        }
    }

    fn legal(&self, t: Ty) -> bool {
        self.conv(t).is_some_and(|c| c == t.owned())
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.rw.ssa().value(v).ty().owned()
    }

    fn orig_ty(&self, v: ValueId) -> Ty {
        self.orig.get(&v).cloned().unwrap_or_else(|| self.ty(v))
    }

    fn r(&self, o: OpId) -> ValueId {
        self.rw.ssa().op(o).result(0)
    }

    /// 改写后的操作数（上游的 adaptor）：没改写过的宽类型值先转成新类型
    fn adapt(&mut self, v: ValueId) -> ValueId {
        if let Some(&m) = self.map.get(&v) {
            return m;
        }
        let t = self.ty(v);
        if self.orig.contains_key(&v) || self.legal(&t) {
            return v;
        }
        let Some(n) = self.conv(&t) else { return v };
        let h_outputs = alloc::vec![self.rw.ssa().cfg().interners().legacy_ty(&n)];
        let c = self.rw.create_at(&builtin::UnrealizedConversionCast { inputs: vec![v], outputs: h_outputs, ..Default::default() }, self.at);
        self.r(c)
    }

    fn illegal(&self, o: OpId) -> bool {
        let ssa = self.rw.ssa();
        let op = ssa.op(o);
        let watched = if self.memref {
            matches!(op.dialect(), "arith" | "memref" | "vector")
        } else {
            op.dialect() == "arith" || op.is::<func::Call>() || op.is::<func::Return>() || op.is::<vector::PrintOp>()
        };
        watched && (op.operands().iter().any(|&v| !self.legal(&self.orig_ty(v))) || op.results().iter().any(|&v| !self.legal(&self.ty(v))))
    }

    /// 函数签名：入口块参数原地改类型
    fn signature(&mut self, f: OpId) -> Result<(), String> {
        let Some(mut x) = self.rw.ssa().op(f).get::<func::FuncOp>() else { return Ok(()) };
        if self.legal(&x.function_type) {
            return Ok(());
        }
        let Some(n) = self.conv(&x.function_type) else { return Err(String::from("failed to legalize operation 'func.func'")) };
        let body = self.rw.ssa().op(f).region(0);
        if let Some(&entry) = self.rw.ssa().region(body).blocks().first() {
            for a in self.rw.ssa().block(entry).args().to_vec() {
                let t = self.ty(a);
                if let Some(c) = self.conv(&t)
                    && c != t
                {
                    self.orig.insert(a, t);
                    self.rw.set_arg_type(a, self.rw.ssa().cfg().interners().legacy_ty(&c));
                }
            }
        }
        x.function_type = n;
        self.rw.update(f, &x);
        Ok(())
    }

    /// 别的 op 还用着的旧值改用转换回去的新值，再删掉改写过的 op
    fn finish(&mut self, done: &[OpId]) {
        let set: BTreeSet<OpId> = done.iter().copied().collect();
        for &o in done {
            for r in self.rw.ssa().op(o).results().to_vec() {
                let Some(&m) = self.map.get(&r) else { continue };
                if !self.rw.ssa().value(r).uses().iter().any(|u| !set.contains(&u.op)) {
                    continue;
                }
                let t = self.ty(r);
                let n = if self.ty(m) == t {
                    m
                } else {
                    let h_outputs = alloc::vec![self.rw.ssa().cfg().interners().legacy_ty(&t)];
                    let c = self.rw.create_at(&builtin::UnrealizedConversionCast { inputs: vec![m], outputs: h_outputs, ..Default::default() }, At::Before(o));
                    self.r(c)
                };
                self.rw.replace_all_uses(r, n);
            }
        }
        for &o in done.iter().rev() {
            self.rw.erase(o);
        }
    }

    // ------------------------------------------------------------ 构造帮手

    /// 取最内维的第 `off` 个（上游 `extractLastDimSlice`）
    fn slice(&mut self, v: ValueId, off: i64) -> ValueId {
        let t = self.ty(v);
        let shape = vshape(&t).unwrap_or_default();
        let elem = t.element_type().owned();
        if shape.len() <= 1 {
            let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&elem);
            let o = self.rw.create_at(&vector::ExtractOp { source: v, static_position: Attribute::dense_i64(&[off]), result: result_ty, ..Default::default() }, self.at);
            return self.r(o);
        }
        let mut offsets = vec![0i64; shape.len()];
        offsets[shape.len() - 1] = off;
        let mut sizes = shape.clone();
        sizes[shape.len() - 1] = 1;
        let strides = vec![1i64; shape.len()];
        let result = Type::vector(&sizes, &[], elem);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let o = self.rw.create_at(&vector::ExtractStridedSliceOp { source: v, offsets: Attribute::int_array(&offsets), sizes: Attribute::int_array(&sizes), strides: Attribute::int_array(&strides), result: result_ty, ..Default::default() }, self.at);
        self.r(o)
    }

    fn halves(&mut self, v: ValueId) -> (ValueId, ValueId) {
        (self.slice(v, 0), self.slice(v, 1))
    }

    /// 去掉末尾的 `x1` 维（不是向量时原样）
    fn drop_x1(&mut self, v: ValueId) -> ValueId {
        let t = self.ty(v);
        let Some(mut s) = vshape(&t) else { return v };
        s.pop();
        let result = Type::vector(&s, &[], t.element_type().owned());
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let o = self.rw.create_at(&vector::ShapeCastOp { source: v, result: result_ty, ..Default::default() }, self.at);
        self.r(o)
    }

    /// 末尾添一个 `x1` 维（不是向量时原样）
    fn append_x1(&mut self, v: ValueId) -> ValueId {
        let t = self.ty(v);
        let Some(mut s) = vshape(&t) else { return v };
        s.push(1);
        let result = Type::vector(&s, &[], t.element_type().owned());
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let o = self.rw.create_at(&vector::ShapeCastOp { source: v, result: result_ty, ..Default::default() }, self.at);
        self.r(o)
    }

    /// 放进最内维的第 `off` 个（上游 `insertLastDimSlice`）
    fn insert(&mut self, src: ValueId, dest: ValueId, off: i64) -> ValueId {
        let dt = self.ty(dest);
        let rank = vshape(&dt).map_or(1, |s| s.len());
        let o = if matches!(self.ty(src), TypeData::Integer { .. }) {
            self.rw.create_at(&vector::InsertOp { value_to_store: src, dest, static_position: Attribute::dense_i64(&[off]), result: self.rw.ssa().cfg().interners().legacy_ty(&dt), ..Default::default() }, self.at)
        } else {
            let mut offsets = vec![0i64; rank];
            offsets[rank - 1] = off;
            let strides = vec![1i64; rank];
            self.rw.create_at(&vector::InsertStridedSliceOp { value_to_store: src, dest, offsets: Attribute::int_array(&offsets), strides: Attribute::int_array(&strides), result: self.rw.ssa().cfg().interners().legacy_ty(&dt), ..Default::default() }, self.at)
        };
        self.r(o)
    }

    /// 整数（或整数向量）的常量 `k`（上游 `createScalarOrSplatConstant`）
    fn splat(&mut self, t: Ty, k: i128) -> ValueId {
        let w = t.element_type().int_width().map_or(64, |(w, _)| w);
        let v = Scalar::Int(ApInt::new(w, k));
        let value = if vshape(t).is_some() { Attribute::from(Const::splat(v, t.owned())) } else { Attribute::from(Const::scalar(v, t.owned())) };
        let h_result = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let o = self.rw.create_at(&arith::Constant { value, result: h_result, ..Default::default() }, self.at);
        self.r(o)
    }

    /// 浮点（或浮点向量）的常量 `x`
    fn float(&mut self, t: Ty, x: f64) -> ValueId {
        let TypeData::Float(kind) = t.element_type() else { return self.splat(t, 0) };
        let mut f = ApFloat::from_f64(*kind, x);
        // 不能精确表示时用无穷（同上游）
        if f.is_some_and(|y| y.to_f64() != x) {
            f = ApFloat::from_f64(*kind, f64::INFINITY);
        }
        let v = Scalar::Float(f.unwrap_or_else(|| ApFloat::from_f64(mlircontext::FloatKind::F64, x).unwrap_or_else(|| unreachable!())));
        let value = if vshape(t).is_some() { Attribute::from(Const::splat(v, t.owned())) } else { Attribute::from(Const::scalar(v, t.owned())) };
        let h_result = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let o = self.rw.create_at(&arith::Constant { value, result: h_result, ..Default::default() }, self.at);
        self.r(o)
    }

    /// 由各半组成结果（上游 `constructResultVector`）
    fn construct(&mut self, t: Ty, parts: &[ValueId]) -> ValueId {
        let mut v = self.splat(t, 0);
        for (i, &p) in parts.iter().enumerate() {
            v = self.insert(p, v, i as i64);
        }
        v
    }

    fn cmpi(&mut self, predicate: CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = i1_like(&self.ty(lhs));
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let o = self.rw.create_at(&arith::CmpI { predicate, lhs, rhs, result: result_ty, ..Default::default() }, self.at);
        self.r(o)
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let result = self.ty(true_value);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let o = self.rw.create_at(&arith::Select { condition, true_value, false_value, result: result_ty, ..Default::default() }, self.at);
        self.r(o)
    }

    fn bin(&mut self, k: Bin, lhs: ValueId, rhs: ValueId) -> ValueId {
        let result = self.ty(lhs);
        let at = self.at;
        let o = match k {
            Bin::Add => self.rw.create_at(&arith::AddI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Sub => self.rw.create_at(&arith::SubI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Mul => self.rw.create_at(&arith::MulI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::And => self.rw.create_at(&arith::AndI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Or => self.rw.create_at(&arith::OrI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Xor => self.rw.create_at(&arith::XOrI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Shl => self.rw.create_at(&arith::ShLI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
            Bin::Shru => self.rw.create_at(&arith::ShRUI { lhs, rhs, result: self.rw.ssa().cfg().interners().legacy_ty(&result), ..Default::default() }, at),
        };
        self.r(o)
    }

    /// 窄类型的扩展（同类型时原样，同上游 `createOrFold`）
    fn ext(&mut self, signed: bool, input: ValueId, out: Ty) -> ValueId {
        if self.ty(input) == out {
            return input;
        }
        let o = if signed {
            self.rw.create_at(&arith::ExtSI { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
        } else {
            self.rw.create_at(&arith::ExtUI { input, out: self.rw.ssa().cfg().interners().legacy_ty(&out), ..Default::default() }, self.at)
        };
        self.r(o)
    }

    // ------------------------------------------------------------ 各 op 的展开（操作数是改写后的值，`old` 是原类型）

    /// 宽整数常量
    fn wide_const(&mut self, old: Ty, values: &[ApInt]) -> Option<ValueId> {
        let new = self.conv(old)?;
        let mut parts = Vec::with_capacity(values.len() * 2);
        for &a in values {
            parts.push(Scalar::Int(a.trunc(self.w)));
            parts.push(Scalar::Int(a.lshr(self.w).trunc(self.w)));
        }
        if parts.iter().all(|p| *p == parts[0]) {
            parts.truncate(1);
        }
        let value = Attribute::from(Const { ty: new.clone(), values: parts, elements: true });
        let h_result = self.rw.ssa().cfg().interners().legacy_ty(&new);
        let o = self.rw.create_at(&arith::Constant { value, result: h_result, ..Default::default() }, self.at);
        Some(self.r(o))
    }

    fn wide_zero(&mut self, old: Ty) -> Option<ValueId> {
        let n = old.element_count().filter(|_| vshape(old).is_some()).unwrap_or(1);
        self.wide_const(old, &vec![ApInt::zero(2 * self.w); n])
    }

    fn addi(&mut self, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let elem = half_ty(&new);
        let (l0, l1) = self.halves(l);
        let (r0, r1) = self.halves(r);
        let t = self.ty(l0);
        let sum_ty = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let overflow_ty = self.rw.ssa().cfg().interners().legacy_ty(&i1_like(&t));
        let o = self.rw.create_at(&arith::AddUIExtended { lhs: l0, rhs: r0, sum: sum_ty, overflow: overflow_ty, ..Default::default() }, self.at);
        let (sum, ov) = (self.rw.ssa().op(o).result(0), self.rw.ssa().op(o).result(1));
        let ov = self.ext(false, ov, elem);
        let h0 = self.bin(Bin::Add, ov, l1);
        let h = self.bin(Bin::Add, h0, r1);
        Some(self.construct(&new, &[sum, h]))
    }

    fn subi(&mut self, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let elem = half_ty(&new);
        let (l0, l1) = self.halves(l);
        let (r0, r1) = self.halves(r);
        let t = self.ty(l0);
        let diff_ty = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let borrow_ty = self.rw.ssa().cfg().interners().legacy_ty(&i1_like(&t));
        let o = self.rw.create_at(&arith::SubUIExtended { lhs: l0, rhs: r0, diff: diff_ty, borrow: borrow_ty, ..Default::default() }, self.at);
        let (diff, b) = (self.rw.ssa().op(o).result(0), self.rw.ssa().op(o).result(1));
        let b = self.ext(false, b, elem);
        let h0 = self.bin(Bin::Sub, l1, b);
        let h = self.bin(Bin::Sub, h0, r1);
        Some(self.construct(&new, &[diff, h]))
    }

    fn muli(&mut self, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let (l0, l1) = self.halves(l);
        let (r0, r1) = self.halves(r);
        let t = self.ty(l0);
        let low_ty = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let high_ty = self.rw.ssa().cfg().interners().legacy_ty(&t);
        let o = self.rw.create_at(&arith::MulUIExtended { lhs: l0, rhs: r0, low: low_ty, high: high_ty, ..Default::default() }, self.at);
        let (low, high) = (self.rw.ssa().op(o).result(0), self.rw.ssa().op(o).result(1));
        let lh = self.bin(Bin::Mul, l0, r1);
        let hl = self.bin(Bin::Mul, l1, r0);
        let h = self.bin(Bin::Add, high, lh);
        let h = self.bin(Bin::Add, h, hl);
        Some(self.construct(&new, &[low, h]))
    }

    fn bitwise(&mut self, k: Bin, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let (l0, l1) = self.halves(l);
        let (r0, r1) = self.halves(r);
        let a = self.bin(k, l0, r0);
        let b = self.bin(k, l1, r1);
        Some(self.construct(&new, &[a, b]))
    }

    fn cmp(&mut self, pred: CmpIPredicate, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        self.conv(old)?;
        let low_pred = match pred {
            CmpIPredicate::sge => CmpIPredicate::uge,
            CmpIPredicate::sgt => CmpIPredicate::ugt,
            CmpIPredicate::sle => CmpIPredicate::ule,
            CmpIPredicate::slt => CmpIPredicate::ult,
            p => p,
        };
        let (l0, l1) = self.halves(l);
        let (r0, r1) = self.halves(r);
        let lo = self.cmpi(low_pred, l0, r0);
        let hi = self.cmpi(pred, l1, r1);
        let res = match pred {
            CmpIPredicate::eq => self.bin(Bin::And, lo, hi),
            CmpIPredicate::ne => self.bin(Bin::Or, lo, hi),
            _ => {
                let eq = self.cmpi(CmpIPredicate::eq, l1, r1);
                self.select(eq, lo, hi)
            }
        };
        Some(self.drop_x1(res))
    }

    fn sel(&mut self, c: ValueId, t: ValueId, f: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let (t0, t1) = self.halves(t);
        let (f0, f1) = self.halves(f);
        let c = self.append_x1(c);
        let a = self.select(c, t0, f0);
        let b = self.select(c, t1, f1);
        Some(self.construct(&new, &[a, b]))
    }

    /// `shli` / `shrui`
    fn shift(&mut self, left: bool, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let half = half_ty(&new);
        let w = i128::from(self.w);
        let (l0, l1) = self.halves(l);
        let r0 = self.slice(r, 0);
        let zero = self.splat(&half, 0);
        let width = self.splat(&half, w);
        let illegal = self.cmpi(CmpIPredicate::uge, r0, width);
        if left {
            let s0 = self.bin(Bin::Shl, l0, r0);
            let res0 = self.select(illegal, zero, s0);
            let capped = self.select(illegal, width, r0);
            let ramt = self.bin(Bin::Sub, width, capped);
            let sr = self.bin(Bin::Shru, l0, ramt);
            let over = self.bin(Bin::Sub, r0, width);
            let sl = self.bin(Bin::Shl, l0, over);
            let s1 = self.bin(Bin::Shl, l1, r0);
            let hi = self.select(illegal, zero, s1);
            let lo = self.select(illegal, sl, sr);
            let res1 = self.bin(Bin::Or, lo, hi);
            Some(self.construct(&new, &[res0, res1]))
        } else {
            let s0 = self.bin(Bin::Shru, l0, r0);
            let res0_low = self.select(illegal, zero, s0);
            let s1 = self.bin(Bin::Shru, l1, r0);
            let res1 = self.select(illegal, zero, s1);
            let capped = self.select(illegal, width, r0);
            let lamt = self.bin(Bin::Sub, width, capped);
            let sl = self.bin(Bin::Shl, l1, lamt);
            let over = self.bin(Bin::Sub, r0, width);
            let sr = self.bin(Bin::Shru, l1, over);
            let res0_high = self.select(illegal, sr, sl);
            let res0 = self.bin(Bin::Or, res0_low, res0_high);
            Some(self.construct(&new, &[res0, res1]))
        }
    }

    fn shrsi(&mut self, l: ValueId, r: ValueId, old: Ty) -> Option<ValueId> {
        self.conv(old)?;
        let l1 = self.slice(l, 1);
        let r0 = self.slice(r, 0);
        let narrow = self.ty(r0);
        let zero = self.splat(&narrow, 0);
        let sign = self.cmpi(CmpIPredicate::slt, l1, zero);
        let sign = self.drop_x1(sign);
        let all_sign = self.extend(true, sign, old)?;
        let max = self.splat(&narrow, i128::from(2 * self.w));
        let n = self.bin(Bin::Sub, max, r0);
        let n = self.drop_x1(n);
        let n = self.extend(false, n, old)?;
        let sign_bits = self.shift(true, all_sign, n, old)?;
        let shrui = self.shift(false, l, r, old)?;
        let shrsi = self.bitwise(Bin::Or, shrui, sign_bits, old)?;
        let noop = self.cmpi(CmpIPredicate::eq, r0, zero);
        let noop = self.drop_x1(noop);
        self.sel(noop, l, shrsi, old)
    }

    /// `extsi` / `extui` 到宽类型
    fn extend(&mut self, signed: bool, input: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let comp = half_ty(&new);
        let operand = self.append_x1(input);
        let extended = self.ext(signed, operand, comp.clone());
        if signed {
            let zero = self.splat(&comp, 0);
            let sign = self.cmpi(CmpIPredicate::slt, extended, zero);
            let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&comp);
            let o = self.rw.create_at(&arith::ExtSI { input: sign, out: out_ty, ..Default::default() }, self.at);
            let sv = self.r(o);
            Some(self.construct(&new, &[extended, sv]))
        } else {
            let zero = self.splat(&new, 0);
            Some(self.insert(extended, zero, 0))
        }
    }

    fn trunci(&mut self, input: ValueId, out: Ty) -> Option<ValueId> {
        if !self.legal(out) {
            return None;
        }
        let e = self.slice(input, 0);
        let e = self.drop_x1(e);
        if self.ty(e) == *out {
            return Some(e);
        }
        let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let o = self.rw.create_at(&arith::TruncI { input: e, out: out_ty, ..Default::default() }, self.at);
        Some(self.r(o))
    }

    fn uitofp(&mut self, input: ValueId, old: Ty, out: Ty) -> Option<ValueId> {
        self.conv(old)?;
        let (lo, hi) = self.halves(input);
        let lo = self.drop_x1(lo);
        let hi = self.drop_x1(hi);
        let ht = self.ty(hi);
        let zero = self.splat(&ht, 0);
        let hi_zero = self.cmpi(CmpIPredicate::eq, hi, zero);
        let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let lo_fp = self.rw.create_at(&arith::UIToFP { input: lo, out: out_ty, ..Default::default() }, self.at);
        let lo_fp = self.r(lo_fp);
        let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let hi_fp = self.rw.create_at(&arith::UIToFP { input: hi, out: out_ty, ..Default::default() }, self.at);
        let hi_fp = self.r(hi_fp);
        let pow = self.float(out, 2f64.powi(self.w as i32));
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let m = self.rw.create_at(&arith::MulF { lhs: hi_fp, rhs: pow, result: result_ty, ..Default::default() }, self.at);
        let m = self.r(m);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let a = self.rw.create_at(&arith::AddF { lhs: lo_fp, rhs: m, result: result_ty, ..Default::default() }, self.at);
        let a = self.r(a);
        Some(self.select(hi_zero, lo_fp, a))
    }

    fn sitofp(&mut self, input: ValueId, old: Ty, out: Ty) -> Option<ValueId> {
        let zero = self.wide_zero(old)?;
        let neg_c = self.cmp(CmpIPredicate::slt, input, zero, old)?;
        let neg = self.subi(zero, input, old)?;
        let abs = self.sel(neg_c, neg, input, old)?;
        let abs_fp = self.uitofp(abs, old, out)?;
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&out);
        let n = self.rw.create_at(&arith::NegF { operand: abs_fp, result: result_ty, ..Default::default() }, self.at);
        let n = self.r(n);
        Some(self.select(neg_c, n, abs_fp))
    }

    fn fptoui(&mut self, input: ValueId, old: Ty) -> Option<ValueId> {
        let new = self.conv(old)?;
        let fp = self.ty(input);
        let half = match vshape(&fp) {
            Some(s) => Type::vector(&s, &[], int_ty(self.w)),
            None => int_ty(self.w),
        };
        let pow = self.float(&fp, 2f64.powi(self.w as i32));
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&fp);
        let d = self.rw.create_at(&arith::DivF { lhs: input, rhs: pow, result: result_ty, ..Default::default() }, self.at);
        let d = self.r(d);
        let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&half);
        let hi = self.rw.create_at(&arith::FPToUI { input: d, out: out_ty, ..Default::default() }, self.at);
        let hi = self.r(hi);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&fp);
        let rem = self.rw.create_at(&arith::RemF { lhs: input, rhs: pow, result: result_ty, ..Default::default() }, self.at);
        let rem = self.r(rem);
        let out_ty = self.rw.ssa().cfg().interners().legacy_ty(&half);
        let lo = self.rw.create_at(&arith::FPToUI { input: rem, out: out_ty, ..Default::default() }, self.at);
        let lo = self.r(lo);
        let hi = self.append_x1(hi);
        let lo = self.append_x1(lo);
        Some(self.construct(&new, &[lo, hi]))
    }

    fn fptosi(&mut self, input: ValueId, old: Ty) -> Option<ValueId> {
        self.conv(old)?;
        let fp = self.ty(input);
        let zero = self.float(&fp, 0.0);
        let zero_int = self.wide_zero(old)?;
        let result = i1_like(&fp);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
        let neg = self.rw.create_at(&arith::CmpF { predicate: CmpFPredicate::olt, lhs: input, rhs: zero, result: result_ty, ..Default::default() }, self.at);
        let neg = self.r(neg);
        let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&fp);
        let n = self.rw.create_at(&arith::NegF { operand: input, result: result_ty, ..Default::default() }, self.at);
        let n = self.r(n);
        let abs = self.select(neg, n, input);
        let res = self.fptoui(abs, old)?;
        let negated = self.subi(zero_int, res, old)?;
        self.sel(neg, negated, res, old)
    }

    /// 按 op 改写
    fn convert(&mut self, o: OpId) -> Option<Done> {
        let ssa = self.rw.ssa();
        let op = ssa.op(o);
        let operands = op.operands().to_vec();
        let old_res = op.results().first().map(|&v| self.ty(v));
        let old_in = operands.first().map(|&v| self.orig_ty(v));
        if let Some(r) = op.get::<func::Return>() {
            let operands: Vec<ValueId> = r.operands.iter().map(|&v| self.adapt(v)).collect();
            self.rw.update(o, &func::Return { operands, ..r });
            return Some(Done::Updated);
        }
        if let Some(c) = op.get::<func::Call>() {
            let operands: Vec<ValueId> = c.operands.iter().map(|&v| self.adapt(v)).collect();
            let results: Vec<Ty> = c.results.iter().map(|t| self.conv(self.rw.ssa().cfg().interners().legacy_type(*t))).collect::<Option<_>>()?;
            let results_ty: Vec<Ty> = (&results).iter().map(|t| self.rw.ssa().cfg().interners().legacy_ty(t)).collect();
            let n = self.rw.create_at(&func::Call { operands, results: results_ty, ..c }, self.at);
            return Some(Done::Replace(self.rw.ssa().op(n).results().to_vec()));
        }
        if let Some(x) = op.get::<memref::AllocOp>() {
            let memref = self.conv(self.rw.ssa().cfg().interners().legacy_type(x.memref))?;
            let dynamic_sizes: Vec<ValueId> = x.dynamic_sizes.iter().map(|&v| self.adapt(v)).collect();
            let symbol_operands: Vec<ValueId> = x.symbol_operands.iter().map(|&v| self.adapt(v)).collect();
            let memref_ty = self.rw.ssa().cfg().interners().legacy_ty(&memref);
            let n = self.rw.create_at(&memref::AllocOp { dynamic_sizes, symbol_operands, memref: memref_ty, ..x }, self.at);
            return Some(Done::Replace(vec![self.r(n)]));
        }
        if let Some(x) = op.get::<memref::LoadOp>() {
            let result = self.conv(self.rw.ssa().cfg().interners().legacy_type(x.result))?;
            let m = self.adapt(x.memref);
            let indices: Vec<ValueId> = x.indices.iter().map(|&v| self.adapt(v)).collect();
            let result_ty = self.rw.ssa().cfg().interners().legacy_ty(&result);
            let n = self.rw.create_at(&memref::LoadOp { memref: m, indices, result: result_ty, ..x }, self.at);
            return Some(Done::Replace(vec![self.r(n)]));
        }
        if let Some(x) = op.get::<memref::StoreOp>() {
            self.conv(&self.orig_ty(x.memref))?;
            let value = self.adapt(x.value);
            let m = self.adapt(x.memref);
            let indices: Vec<ValueId> = x.indices.iter().map(|&v| self.adapt(v)).collect();
            self.rw.create_at(&memref::StoreOp { value, memref: m, indices, ..x }, self.at);
            return Some(Done::Replace(Vec::new()));
        }
        if let Some(p) = op.get::<vector::PrintOp>() {
            let source: Vec<ValueId> = p.source.iter().map(|&v| self.adapt(v)).collect();
            self.rw.create_at(&vector::PrintOp { source, ..Default::default() }, self.at);
            return Some(Done::Replace(Vec::new()));
        }
        let a: Vec<ValueId> = operands.iter().map(|&v| self.adapt(v)).collect();
        let ssa = self.rw.ssa();
        let op = ssa.op(o);
        let res = old_res?;
        let v = if let Some(c) = op.get::<arith::Constant>() {
            let vals: Vec<ApInt> = match Const::elements_attr(&c.value) {
                Some(k) => {
                    let n = if k.is_splat() { res.element_count().unwrap_or(1) } else { k.values.len() };
                    (0..n).map(|i| k.at(i).int()).collect::<Option<_>>()?
                }
                None => vec![c.value.int_at(&Type::int(2 * self.w))?],
            };
            self.wide_const(&res, &vals)?
        } else if op.is::<arith::AddI>() {
            self.addi(a[0], a[1], &res)?
        } else if op.is::<arith::SubI>() {
            self.subi(a[0], a[1], &res)?
        } else if op.is::<arith::MulI>() {
            self.muli(a[0], a[1], &res)?
        } else if op.is::<arith::AndI>() {
            self.bitwise(Bin::And, a[0], a[1], &res)?
        } else if op.is::<arith::OrI>() {
            self.bitwise(Bin::Or, a[0], a[1], &res)?
        } else if op.is::<arith::XOrI>() {
            self.bitwise(Bin::Xor, a[0], a[1], &res)?
        } else if let Some(c) = op.get::<arith::CmpI>() {
            self.cmp(c.predicate, a[0], a[1], &old_in?)?
        } else if op.is::<arith::Select>() {
            self.sel(a[0], a[1], a[2], &res)?
        } else if op.is::<arith::ShLI>() {
            self.shift(true, a[0], a[1], &res)?
        } else if op.is::<arith::ShRUI>() {
            self.shift(false, a[0], a[1], &res)?
        } else if op.is::<arith::ShRSI>() {
            self.shrsi(a[0], a[1], &res)?
        } else if let Some(pred) = minmax(ssa, o) {
            let c = self.cmp(pred, a[0], a[1], &res)?;
            self.sel(c, a[0], a[1], &res)?
        } else if op.is::<arith::ExtSI>() {
            self.extend(true, a[0], &res)?
        } else if op.is::<arith::ExtUI>() {
            self.extend(false, a[0], &res)?
        } else if op.is::<arith::TruncI>() {
            self.trunci(a[0], &res)?
        } else if op.is::<arith::IndexCast>() || op.is::<arith::IndexCastUI>() {
            let unsigned = op.is::<arith::IndexCastUI>();
            let in_ty = old_in?;
            if matches!(res.element_type(), Ty::INDEX) {
                self.conv(&in_ty)?;
                let e = self.slice(a[0], 0);
                let e = self.drop_x1(e);
                let n = if unsigned {
                    self.rw.create_at(&arith::IndexCastUI { input: e, out: self.rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }, self.at)
                } else {
                    self.rw.create_at(&arith::IndexCast { input: e, out: self.rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }, self.at)
                };
                self.r(n)
            } else if matches!(in_ty.element_type(), Ty::INDEX) {
                self.conv(&res)?;
                let narrow = match vshape(&res) {
                    Some(s) => Type::vector(&s, &[], int_ty(self.w)),
                    None => int_ty(self.w),
                };
                let n = if unsigned {
                    self.rw.create_at(&arith::IndexCastUI { input: a[0], out: self.rw.ssa().cfg().interners().legacy_ty(&narrow), ..Default::default() }, self.at)
                } else {
                    self.rw.create_at(&arith::IndexCast { input: a[0], out: self.rw.ssa().cfg().interners().legacy_ty(&narrow), ..Default::default() }, self.at)
                };
                let n = self.r(n);
                self.extend(!unsigned, n, &res)?
            } else {
                return None;
            }
        } else if op.is::<arith::SIToFP>() {
            self.sitofp(a[0], &old_in?, &res)?
        } else if op.is::<arith::UIToFP>() {
            self.uitofp(a[0], &old_in?, &res)?
        } else if op.is::<arith::FPToSI>() {
            self.fptosi(a[0], &res)?
        } else if op.is::<arith::FPToUI>() {
            self.fptoui(a[0], &res)?
        } else {
            return None;
        };
        Some(Done::Replace(vec![v]))
    }
}

/// max / min 对应的比较
fn minmax(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<CmpIPredicate> {
    let op = ssa.op(o);
    if op.is::<arith::MaxUI>() {
        Some(CmpIPredicate::ugt)
    } else if op.is::<arith::MaxSI>() {
        Some(CmpIPredicate::sgt)
    } else if op.is::<arith::MinUI>() {
        Some(CmpIPredicate::ult)
    } else if op.is::<arith::MinSI>() {
        Some(CmpIPredicate::slt)
    } else {
        None
    }
}

/// 窄类型的二元整数 op
#[derive(Clone, Copy)]
enum Bin {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    Shru,
}

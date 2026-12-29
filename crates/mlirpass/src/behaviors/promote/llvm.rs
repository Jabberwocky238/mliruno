//! llvm 方言的槽：入口块里元素个数为常量 1 的 `llvm.alloca`（LLVM 语义下每次执行到 alloca 都分配一次，所以只提升入口块的），
//! 由类型与元素类型相同、非 volatile 的 `llvm.load` / `llvm.store` 访问（原子的也行，同 MLIR）。初值为 `llvm.mlir.undef`。
//! 可删的用法（MLIR `canUsesBeRemoved`）：`lifetime.start/end`、`invariant.start/end`、`dbg.declare`；
//! 地址别名：`bitcast`、`addrspacecast`、全零常量下标的 `getelementptr`、`launder/strip.invariant.group`。
//! 读写类型可与槽不同（MLIR `areConversionCompatible`）：读不宽于槽、写不宽于槽，结构体 / 数组 / 可伸缩向量 / 指针向量除外；
//! 同宽的经整数 `bitcast`（指针用 `ptrtoint` / `inttoptr`，指针之间 `addrspacecast`），窄读截断（大端先右移），
//! 窄写零扩展后与原值按掩码拼（大端先左移）。大小端取自外层 `dlti.dl_spec` 的 `dlti.endianness`。
//! `memset`（整槽、整数 / 浮点、宽度是字节的整数倍）是写，值为把那个字节铺满；整槽的 `memcpy` / `memmove`
//! 写进槽是写（值从源读出），从槽里拷出去是读（提升后改成把当前值存到目标）。易变的都不提升。
//! 不做 SROA，不处理 gep 进槽内部。

use crate::consts::ConstQuery;
use mlircontext::{Attr, AttrData, FloatKind, Op as _, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApInt, Const, Shaped};
use mlirformat::dialects::dlti::DlSpec;
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use super::{Access, Allocation,  SlotAccess};

/// 值 `v` 是常量 1（`llvm.mlir.constant(1 : iN)`）
fn is_one(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let Some(def) = ssa.value(v).defining_op() else { return false };
    let Some(c) = ssa.op(def).get::<llvm::ConstantOp>() else { return false };
    matches!(&c.value, AttrData::Int { .. }) && c.value.as_i64() == Some(1)
}

impl<'a> Allocation<'a> for llvm::AllocaOp {
    fn slot(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<(ValueId, Ty)> {
        if self.inalloca || !is_one(ssa, self.array_size) {
            return None;
        }
        let home = ssa.op(op).parent_block()?;
        if ssa.region(ssa.block(home).parent()?).blocks().first() != Some(&home) {
            return None;
        }
        let AttrData::Type(elem) = &self.elem_type else { return None };
        Some((ssa.op(op).result(0), elem.clone()))
    }

    fn default_value(&self, ssa: &mut StaticSingleAssignment<'_>, at: At, elem: Ty) -> Option<ValueId> {
        // 同上游 `LLVM::AllocaOp::getDefaultValue`：没写过就读到 `llvm.mlir.undef`
        let u = llvm::UndefOp { res: ssa.cfg().interners().legacy_ty(&elem), ..Default::default() };
        let op = ssa.create("llvm.mlir.undef", mlircontext::Op::state(&u, ssa.cfg().interners()));
        ssa.op_mut(op).insert(at);
        Some(ssa.op(op).result(0))
    }
}

/// 槽 `slot` 的元素类型（分配它的 `llvm.alloca` 的 `elem_type`）
fn elem_of(ssa: &StaticSingleAssignment<'_>, slot: ValueId) -> Option<Ty> {
    match llvm::AllocaOp::elem_type_of(ssa, ssa.value(slot).defining_op()?)? {
        AttrData::Type(t) => Some(t.clone()),
        _ => None,
    }
}

impl<'a> SlotAccess<'a> for llvm::LoadOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        let dl = layout(ssa, op);
        let ok = elem_of(ssa, slot).is_some_and(|e| compatible(dl, ssa.cfg().interners().legacy_type(self.res), &e, true));
        (!self.volatile_ && self.addr == slot && ok).then(|| Access::Load(ssa.op(op).result(0)))
    }

    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        let res = ssa.cfg().interners().legacy_type(self.res).clone();
        Conv { ssa, before: op }.extract(reaching, &res)
    }
}

impl<'a> SlotAccess<'a> for llvm::StoreOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        let dl = layout(ssa, op);
        let ok = elem_of(ssa, slot).is_some_and(|e| compatible(dl, &e, ssa.value(self.value).ty(), false));
        (!self.volatile_ && self.addr == slot && self.value != slot && ok).then_some(Access::Store(self.value))
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        Some(Conv { ssa, before: op }.insert(self.value, reaching))
    }
}

/// 只用到地址的 op：用到槽（或它的别名）就是可删的用法
impl<'a> SlotAccess<'a> for llvm::LifetimeStartOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::LifetimeEndOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

/// 结果（标记）只给 `invariant.end` 用时可删
impl<'a> SlotAccess<'a> for llvm::InvariantStartOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        let token = ssa.op(op).result(0);
        let only_end = ssa.value(token).uses().iter().all(|u| ssa.op(u.op).is::<llvm::InvariantEndOp>());
        (self.ptr == slot && only_end).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::InvariantEndOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then_some(Access::Discard)
    }
}

/// 槽提升后变量的位置信息随之丢掉（上游会换成 `dbg.value`，这里直接删）
impl<'a> SlotAccess<'a> for llvm::DbgDeclareOp {
    fn access(&self, _: &StaticSingleAssignment<'_>, _: OpId, slot: ValueId) -> Option<Access> {
        (self.addr == slot).then_some(Access::Discard)
    }
}

impl<'a> SlotAccess<'a> for llvm::BitcastOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.arg == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::AddrSpaceCastOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.arg == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

/// 下标全是常量 0 的 `getelementptr` 就是原地址
impl<'a> SlotAccess<'a> for llvm::GEPOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        let zero = self.dynamic_indices.is_empty() && self.raw_constant_indices.ints()?.iter().all(|&i| i == 0);
        (self.base == slot && zero).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::LaunderInvariantGroupOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

impl<'a> SlotAccess<'a> for llvm::StripInvariantGroupOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        (self.ptr == slot).then(|| Access::Forward(ssa.op(op).result(0)))
    }
}

/// 能做位转换的类型（MLIR `isSupportedTypeForConversion`）：不是结构体 / 数组，向量不可伸缩、元素不是指针
fn convertible(t: Ty) -> bool {
    if let Ok(v) = Shaped::vector(t) {
        return !v.is_scalable() && !is_ptr(t.element_type());
    }
    !matches!(t, TypeData::Extended(e) if e.name == "llvm.struct" || e.name == "llvm.array")
}

fn is_ptr(t: Ty) -> bool {
    matches!(t, TypeData::Extended(e) if e.name == "llvm.ptr")
}

/// 外层最近的 `dlti.dl_spec`（文字；外层模块没写为空）。看不到外层模块时（pass 管理器把函数单独拆出去跑）为 `None`：
/// 此时数据布局未知，依赖它的转换（指针宽度、宽窄不同的读写）一律不做
/// （外层 `None`：布局未知；内层 `None`：在 module 里但没写 `dlti.dl_spec`，按缺省）
fn layout<'s, 'a>(ssa: &'s StaticSingleAssignment<'_>, op: OpId) -> Option<Option<Attr>> {
    let mut cur = ssa.op(op).parent_op();
    let mut module = false;
    while let Some(p) = cur {
        if let Some(v) = ssa.op(p).data().attr(ssa.cfg().interners(), "dlti.dl_spec") {
            return Some(Some(v));
        }
        module |= ssa.op(p).is::<mlirformat::dialects::builtin::ModuleOp>();
        cur = ssa.op(p).parent_op();
    }
    module.then_some(None)
}

/// 指针的位数：数据布局里写了这种指针（`!llvm.ptr<N> = dense<[位数, ..]>`、`dense<位数>`，或
/// `#dlti.dl_entry<!llvm.ptr<N>, dense<..>>`）就取第一个数，缺省 64
fn ptr_bits(dl: Option<Attr>, t: Ty) -> u32 {
    let first = || {
        let v = DlSpec::of(dl?)?.type_entry(t)?;
        u32::try_from(Const::try_from(&v).ok()?.values.first()?.int()?.unsigned()).ok()
    };
    first().unwrap_or(64)
}

/// 类型的位数（数据布局 `dl`：指针取 [`ptr_bits`]）
fn bits(dl: Option<Attr>, t: Ty) -> Option<u32> {
    match t {
        TypeData::Integer { width, .. } => Some(*width),
        TypeData::Float(k) => Some(match k {
            FloatKind::F16 | FloatKind::BF16 => 16,
            FloatKind::F32 | FloatKind::TF32 => 32,
            FloatKind::F64 => 64,
            FloatKind::F80 => 80,
            FloatKind::F128 => 128,
            _ => return None,
        }),
        _ if is_ptr(t) => Some(ptr_bits(dl, t)),
        _ => {
            Shaped::vector(t).ok()?;
            let n = u32::try_from(t.element_count()?).ok()?;
            Some(n * bits(dl, t.element_type())?)
        }
    }
}

/// 读写类型与槽类型能否互转（MLIR `areConversionCompatible`）：`narrowing` 时目标不宽于源，否则不窄于源
fn compatible(dl: Option<Option<Attr>>, target: Ty, src: Ty, narrowing: bool) -> bool {
    if target == src {
        return true;
    }
    if !convertible(target) || !convertible(src) {
        return false;
    }
    // 数据布局未知：只做不涉及指针的同宽转换
    let Some(dl) = dl else {
        return !is_ptr(target) && !is_ptr(src) && bits(None, target).is_some() && bits(None, target) == bits(None, src);
    };
    let (Some(t), Some(s)) = (bits(dl, target), bits(dl, src)) else { return false };
    if is_ptr(target) && is_ptr(src) {
        return t == s;
    }
    if narrowing { t <= s } else { t >= s }
}

/// `op` 外层的 `dlti.dl_spec` 写了大端
fn big_endian(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    let mut cur = ssa.op(op).parent_op();
    while let Some(p) = cur {
        for (name, v) in ssa.op(p).data().attr_list(ssa.cfg().interners()) {
            if name == "dlti.dl_spec"
                && let Some(e) = DlSpec::of(v).and_then(|s| s.string_entry("dlti.endianness"))
            {
                return matches!(e, AttrData::Str { ref lit, .. } if &**lit == "big");
            }
        }
        cur = ssa.op(p).parent_op();
    }
    false
}

/// 在 `before` 前插转换 op
struct Conv<'s, 'a> {
    ssa: &'s mut StaticSingleAssignment<'_>,
    before: OpId,
}

impl Conv<'_, '_> {
    /// 类型的位数（按 `before` 外层的数据布局）
    fn bits(&self, t: Ty) -> u32 {
        bits(layout(self.ssa, self.before).flatten(), t).unwrap_or(0)
    }
}

impl<'a> Conv<'_, 'a> {
    fn put(&mut self, name: &'static str, state: Operation) -> ValueId {
        let o = self.ssa.create(name, state);
        self.ssa.op_mut(o).insert(At::Before(self.before));
        self.ssa.op(o).result(0)
    }

    fn ty(&self, v: ValueId) -> Ty {
        self.ssa.value(v).ty().clone().into_static()
    }

    /// `bitcast`，顺带折叠（同 `createOrFold` 走 `foldChainableCast`）：同类型得原值，转回去得最初的值，连转并成一次
    fn bitcast(&mut self, arg: ValueId, res: Ty) -> ValueId {
        if self.ssa.value(arg).ty() == &res {
            return arg;
        }
        let arg = match self.ssa.value(arg).defining::<llvm::BitcastOp>() {
            Some(prev) if self.ssa.value(prev.arg).ty() == &res => return prev.arg,
            Some(prev) => prev.arg,
            None => arg,
        };
        self.put("llvm.bitcast", llvm::BitcastOp { arg, res: self.ssa.cfg().interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.cfg().interners()))
    }

    fn int_const(&mut self, ty: Ty, v: i128) -> ValueId {
        let value = Attribute::of_int(v, ty.clone());
        self.put("llvm.mlir.constant", llvm::ConstantOp { value, res: self.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }.state(self.ssa.cfg().interners()))
    }

    /// 同宽整数（整数原样；指针 `ptrtoint`；其余 `bitcast`）（MLIR `castToSameSizedInt`）
    fn to_int(&mut self, v: ValueId) -> ValueId {
        let t = self.ty(v);
        if matches!(t, TypeData::Integer { .. }) {
            return v;
        }
        let res = Type::int(self.bits(&t));
        if is_ptr(&t) {
            return self.put("llvm.ptrtoint", llvm::PtrToIntOp { arg: v, res: self.ssa.cfg().interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.cfg().interners()));
        }
        self.bitcast(v, res)
    }

    /// 整数换成同宽的 `to`（MLIR `castIntValueToSameSizedType`）
    fn from_int(&mut self, v: ValueId, to: Ty) -> ValueId {
        if self.ssa.value(v).ty() == to {
            return v;
        }
        let res = to.clone().into_static();
        if is_ptr(to) {
            return self.put("llvm.inttoptr", llvm::IntToPtrOp { arg: v, res: self.ssa.cfg().interners().legacy_ty(&res), ..Default::default() }.state(self.ssa.cfg().interners()));
        }
        self.bitcast(v, res)
    }

    /// 同宽换类型（MLIR `castSameSizedTypes`）
    fn same_size(&mut self, v: ValueId, to: Ty) -> ValueId {
        let t = self.ty(v);
        if &t == to {
            return v;
        }
        if is_ptr(&t) && is_ptr(to) {
            return self.put("llvm.addrspacecast", llvm::AddrSpaceCastOp { arg: v, res: self.ssa.cfg().interners().legacy_ty(&to), ..Default::default() }.state(self.ssa.cfg().interners()));
        }
        let i = self.to_int(v);
        self.from_int(i, to)
    }

    /// 从槽里的值 `v` 读出 `to`（MLIR `createExtractAndCast`）
    fn extract(&mut self, v: ValueId, to: Ty) -> ValueId {
        let src = self.ty(v);
        let (s, t) = (self.bits(&src), self.bits(to));
        if s == t {
            return self.same_size(v, to);
        }
        let mut x = self.to_int(v);
        if big_endian(self.ssa, self.before) {
            let ity = self.ty(x);
            let k = self.int_const(ity.clone(), i128::from(s - t));
            x = self.put("llvm.lshr", llvm::LShrOp { lhs: x, rhs: k, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
        }
        let x = self.put("llvm.trunc", llvm::TruncOp { arg: x, res: self.ssa.cfg().interners().legacy_ty(&Type::int(t)), ..Default::default() }.state(self.ssa.cfg().interners()));
        self.from_int(x, to)
    }

    /// 写入 `v` 后槽里的值（原值 `reaching`）（MLIR `createInsertAndCast`）
    fn insert(&mut self, v: ValueId, reaching: ValueId) -> ValueId {
        let slot = self.ty(reaching);
        let vt = self.ty(v);
        let (s, w) = (self.bits(&slot), self.bits(&vt));
        if s == w {
            return self.same_size(v, &slot);
        }
        let def = self.to_int(reaching);
        let ity = self.ty(def);
        let val = self.to_int(v);
        let mut val = self.put("llvm.zext", llvm::ZExtOp { arg: val, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
        let big = big_endian(self.ssa, self.before);
        let diff = s - w;
        if big {
            let k = self.int_const(ity.clone(), i128::from(diff));
            val = self.put("llvm.shl", llvm::ShlOp { lhs: val, rhs: k, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
        }
        // 保留的位：大端是低 diff 位，小端是写入宽度以上的位；按有符号打印
        let ones = |n: u32| if n >= 128 { u128::MAX } else { (1u128 << n) - 1 };
        let mask = if big { ones(diff) } else { !ones(w) & ones(s) };
        let signed = if s < 128 && mask >> (s - 1) & 1 == 1 { (mask | !ones(s)) as i128 } else { mask as i128 };
        let m = self.int_const(ity.clone(), signed);
        let kept = self.put("llvm.and", llvm::AndOp { lhs: def, rhs: m, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
        let all = self.put("llvm.or", llvm::OrOp { lhs: kept, rhs: val, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
        self.from_int(all, &slot)
    }
}

/// 整槽长度（字节）的内存内建函数能提升：槽 `slot` 的元素类型有确定的字节数且等于 `len`
fn whole_slot(ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId, len: Option<i128>) -> bool {
    let Some(e) = elem_of(ssa, slot) else { return false };
    let Some(dl) = layout(ssa, op) else { return false };
    bits(dl, &e).is_some_and(|b| b % 8 == 0 && len == Some(i128::from(b / 8)))
}

/// `memset` 能提升：写满整槽，元素是宽度为整字节的整数 / 浮点
fn memset_ok(ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId, dst: ValueId, volatile: Attr, len: Option<i128>) -> bool {
    let scalar = elem_of(ssa, slot).is_some_and(|e| matches!(e, TypeData::Integer { .. } | TypeData::Float(_)));
    dst == slot && (volatile.as_bool() == Some(false)) && scalar && whole_slot(ssa, op, slot, len)
}

impl Conv<'_, '_> {
    /// 字节 `val` 铺满 `ty`（整数或浮点）（MLIR `memsetGetStored`）：常量直接算，否则零扩展后反复左移相或
    fn splat_byte(&mut self, val: ValueId, ty: Ty) -> ValueId {
        let w = self.bits(ty);
        let ity = Type::int(w);
        let v = if let Some(byte) = self.ssa.const_int(val).map(|c| c.unsigned() & 0xff) {
            let mut x = 0u128;
            for k in 0..w / 8 {
                x |= byte << (8 * k);
            }
            let signed = if w < 128 && x >> (w - 1) & 1 == 1 { (x | !((1u128 << w) - 1)) as i128 } else { x as i128 };
            self.int_const(ity.clone(), signed)
        } else if w == 8 {
            val
        } else {
            let mut cur = self.put("llvm.zext", llvm::ZExtOp { arg: val, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
            let mut covered = 8;
            while covered < w {
                let k = self.int_const(ity.clone(), i128::from(covered));
                let sh = self.put("llvm.shl", llvm::ShlOp { lhs: cur, rhs: k, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
                cur = self.put("llvm.or", llvm::OrOp { lhs: cur, rhs: sh, res: self.ssa.cfg().interners().legacy_ty(&ity), ..Default::default() }.state(self.ssa.cfg().interners()));
                covered *= 2;
            }
            cur
        };
        if matches!(ty, TypeData::Float(_)) { self.bitcast(v, ty.clone().into_static()) } else { v }
    }

    /// 从 `src` 读出槽类型的值（`memcpy` 进槽）
    fn load_from(&mut self, src: ValueId, ty: Ty) -> ValueId {
        self.put("llvm.load", llvm::LoadOp { addr: src, res: self.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }.state(self.ssa.cfg().interners()))
    }

    /// 把槽里当前的值存到 `dst`（`memcpy` 出槽）
    fn store_to(&mut self, value: ValueId, dst: ValueId) {
        let o = self.ssa.create("llvm.store", llvm::StoreOp { value, addr: dst, ..Default::default() }.state(self.ssa.cfg().interners()));
        self.ssa.op_mut(o).insert(At::Before(self.before));
    }
}

impl<'a> SlotAccess<'a> for llvm::MemsetOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        memset_ok(ssa, op, slot, self.dst, &self.is_volatile, ssa.const_int(self.len).map(ApInt::signed)).then_some(Access::Store(slot))
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let ty = ssa.value(reaching).ty().clone().into_static();
        Some(Conv { ssa, before: op }.splat_byte(self.val, &ty))
    }
}

impl<'a> SlotAccess<'a> for llvm::MemsetInlineOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        memset_ok(ssa, op, slot, self.dst, &self.is_volatile, self.len.as_i64().map(i128::from)).then_some(Access::Store(slot))
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let ty = ssa.value(reaching).ty().clone().into_static();
        Some(Conv { ssa, before: op }.splat_byte(self.val, &ty))
    }
}

/// 整槽的拷贝：拷进槽是写、拷出槽是读（MLIR `memcpyCanUsesBeRemoved`）；源与目标相同、易变的不提升
fn memcpy_access(ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId, dst: ValueId, src: ValueId, volatile: Attr, len: Option<i128>) -> Option<Access> {
    if dst == src || volatile.as_bool() != Some(false) || !whole_slot(ssa, op, slot, len) {
        return None;
    }
    if dst == slot {
        Some(Access::Store(slot))
    } else if src == slot {
        Some(Access::Read)
    } else {
        None
    }
}

impl<'a> SlotAccess<'a> for llvm::MemcpyOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        memcpy_access(ssa, op, slot, self.dst, self.src, &self.is_volatile, ssa.const_int(self.len).map(ApInt::signed))
    }

    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        Conv { ssa, before: op }.store_to(reaching, self.dst);
        reaching
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let ty = ssa.value(reaching).ty().clone().into_static();
        Some(Conv { ssa, before: op }.load_from(self.src, ty))
    }
}

impl<'a> SlotAccess<'a> for llvm::MemcpyInlineOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        memcpy_access(ssa, op, slot, self.dst, self.src, &self.is_volatile, self.len.as_i64().map(i128::from))
    }

    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        Conv { ssa, before: op }.store_to(reaching, self.dst);
        reaching
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let ty = ssa.value(reaching).ty().clone().into_static();
        Some(Conv { ssa, before: op }.load_from(self.src, ty))
    }
}

impl<'a> SlotAccess<'a> for llvm::MemmoveOp {
    fn access(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, slot: ValueId) -> Option<Access> {
        memcpy_access(ssa, op, slot, self.dst, self.src, &self.is_volatile, ssa.const_int(self.len).map(ApInt::signed))
    }

    fn loaded(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> ValueId {
        Conv { ssa, before: op }.store_to(reaching, self.dst);
        reaching
    }

    fn stored(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, reaching: ValueId) -> Option<ValueId> {
        let ty = ssa.value(reaching).ty().clone().into_static();
        Some(Conv { ssa, before: op }.load_from(self.src, ty))
    }
}

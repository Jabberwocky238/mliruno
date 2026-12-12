//! `Sroa`：上游 mlir 的 `sroa`（`Transforms/SROA.cpp`）——按类型的字段把聚合的内存槽拆成每个字段一个槽。
//! 和 `llvm-sroa`（按访问到的字节区间切，mliruno 专有）不同，这里逐条照上游的 memory-slot 接口
//! （`DestructurableAllocationOpInterface` / `DestructurableAccessorOpInterface` / `SafeMemorySlotAccessOpInterface` /
//! `PromotableOpInterface`，`LLVMMemorySlot.cpp`、`MemRefMemorySlot.cpp`）写，op 直接按类型分派。
//!
//! - 可拆的分配：`llvm.alloca`（个数是常量 1，元素是非空的 `!llvm.struct` 或不超过 16 个元素的 `!llvm.array`）、
//!   `memref.alloca`（静态形状、元素数 2..=16）。
//! - 槽的每个使用：能改接到子槽（accessor：`llvm.getelementptr` / `load` / `store` / `memset` / `memcpy` / `memmove`，
//!   `memref.load` / `store`）；改不了的算"挡路的使用"，挡路的 op 要能把这些使用去掉（`bitcast`、`addrspacecast`、
//!   `lifetime`、`invariant`、调试信息、全零下标的 `getelementptr` 等），否则这个槽不拆。经 `getelementptr` 得到的
//!   指针还要只在界内被访问（safe access）。
//! - 拆出来的子槽是新的分配，会接着再拆，直到不再变化。
//! - 数据布局用 MLIR 的缺省值（不读 `dlti`）：整数 `ceil(w/8)` 字节、对齐 `w < 64` 时取 2 的幂否则 4；指针 8 / 8。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, FloatKind, OpId, Shaped, ShapedKind, Str, Type, ValueId};
use mlirformat::dialects::{arith, llvm, memref};
use mlirformat::{At, Exec, SsaCfg};

use super::super::conversions::Build;
use crate::{Pass, PassCx, PassError};

/// 上游 `sroa`
#[derive(Default)]
pub struct Sroa;

impl Sroa {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for Sroa {
    fn name(&self) -> &str {
        "sroa"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let mut work: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| ssa.op(o).is::<llvm::AllocaOp>() || ssa.op(o).is::<memref::AllocaOp>()).collect();
        loop {
            let mut changed = false;
            let mut next = Vec::new();
            for a in work {
                if !ssa.op(a).exists() {
                    continue;
                }
                match slot_of(ssa, a).and_then(|s| info(ssa, &s).map(|i| (s, i))) {
                    Some((s, i)) => {
                        next.extend(destructure(cx, ssa, a, &s, &i));
                        changed = true;
                    }
                    None => next.push(a),
                }
            }
            work = next;
            if !changed {
                return Ok(());
            }
        }
    }
}

// ---------------------------------------------------------------- 数据布局

/// 子元素的下标（llvm 聚合的 i32 下标 / memref 的坐标）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Index {
    Field(u32),
    Coords(Vec<u64>),
}

/// llvm 聚合类型
enum Agg {
    Struct { packed: bool, fields: Vec<Type<'static>> },
    Array { n: u64, elem: Type<'static> },
}

/// 按最外层逗号切开
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut in_str) = (0i32, 0, false);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if in_str => i += 1,
            b'"' => in_str = !in_str,
            b'(' | b'<' | b'[' | b'{' if !in_str => depth += 1,
            b')' | b'>' | b']' | b'}' if !in_str => depth -= 1,
            b',' if !in_str && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if !s[start..].trim().is_empty() {
        out.push(s[start..].trim());
    }
    out
}

/// llvm 类型体里的元素类型原文（llvm 方言类型在里面省略 `!llvm.` 前缀）
fn nested_type(s: &str) -> Option<Type<'static>> {
    const LLVM_TYPES: [&str; 11] = ["array", "struct", "ptr", "vec", "func", "void", "label", "metadata", "token", "x86_amx", "target"];
    let head = s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next().unwrap_or("");
    // `array <500 x i32>` 这类类型名和 `<` 之间带空格的写法也收
    let t = if LLVM_TYPES.contains(&head) { mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.{head}{}", s[head.len()..].trim_start())) } else { mlirformat::Cursor::fixed_type(s) };
    (t != Type::NoneType).then_some(t)
}

fn ext<'t>(t: &'t Type<'_>) -> Option<(&'t str, &'t str)> {
    let Type::Extended(e) = t else { return None };
    let body = e.body.as_deref().unwrap_or("").trim();
    let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body).trim();
    Some((&*e.name, body))
}

fn agg(t: &Type<'_>) -> Option<Agg> {
    let (name, body) = ext(t)?;
    match name {
        "llvm.array" => {
            let (n, elem) = body.split_once(" x ")?;
            Some(Agg::Array { n: n.trim().parse().ok()?, elem: nested_type(elem.trim())? })
        }
        "llvm.struct" => {
            let rest = if body.starts_with('"') {
                let end = 1 + body[1..].find('"')?;
                body[end + 1..].trim_start().strip_prefix(',')?.trim_start()
            } else {
                body
            };
            let (packed, rest) = match rest.strip_prefix("packed") {
                Some(r) => (true, r.trim_start()),
                None => (false, rest),
            };
            let fields = rest.strip_prefix('(')?.strip_suffix(')')?;
            let fields = split_top(fields).into_iter().map(nested_type).collect::<Option<Vec<_>>>()?;
            Some(Agg::Struct { packed, fields })
        }
        _ => None,
    }
}

fn is_llvm_ptr(t: &Type<'_>) -> bool {
    ext(t).is_some_and(|(n, _)| n == "llvm.ptr")
}

fn float_bits(k: FloatKind) -> u64 {
    match k {
        FloatKind::F4E2M1FN => 4,
        FloatKind::F6E2M3FN | FloatKind::F6E3M2FN => 6,
        FloatKind::BF16 | FloatKind::F16 => 16,
        FloatKind::TF32 => 19,
        FloatKind::F32 => 32,
        FloatKind::F64 => 64,
        FloatKind::F80 => 80,
        FloatKind::F128 => 128,
        _ => 8,
    }
}

fn align_to(x: u64, a: u64) -> u64 {
    x.div_ceil(a.max(1)) * a.max(1)
}

/// MLIR 缺省数据布局下的（字节数，ABI 对齐）
pub(super) fn layout(t: &Type<'_>) -> Option<(u64, u64)> {
    match t {
        Type::Integer { width, .. } => {
            let size = u64::from(*width).div_ceil(8);
            Some((size, if *width < 64 { size.next_power_of_two() } else { 4 }))
        }
        Type::Index => Some((8, 4)),
        Type::Float(k) => {
            let size = float_bits(*k).div_ceil(8);
            Some((size, size.next_power_of_two()))
        }
        Type::Shaped(s) if s.kind == ShapedKind::Vector => {
            let [Dim::Static(n)] = s.shape.as_deref()? else { return None };
            let (es, _) = layout(&s.elem)?;
            let size = (u64::try_from(*n).ok()?.next_power_of_two() * es * 8).div_ceil(8);
            Some((size, size.next_power_of_two()))
        }
        _ if is_llvm_ptr(t) => Some((8, 8)),
        _ => match agg(t)? {
            Agg::Array { n, elem } => {
                let (s, a) = layout(&elem)?;
                Some((align_to(s, a) * n, a))
            }
            Agg::Struct { packed, fields } => {
                let (mut size, mut align) = (0, 1);
                for f in &fields {
                    let (s, a) = layout(f)?;
                    let a = if packed { 1 } else { a };
                    size = align_to(size, a) + s;
                    align = align.max(a);
                }
                Some((align_to(size, align), align))
            }
        },
    }
}

fn size_of(t: &Type<'_>) -> Option<u64> {
    layout(t).map(|l| l.0)
}

/// 可拆的槽：指针、元素类型、子元素
struct Slot {
    ptr: ValueId,
    elem: Type<'static>,
    subs: BTreeMap<Index, Type<'static>>,
}

/// 类型的子元素（上游 `DestructurableTypeInterface::getSubelementIndexMap`）
fn subelements(t: &Type<'_>) -> Option<BTreeMap<Index, Type<'static>>> {
    if let Type::Shaped(s) = t {
        if s.kind != ShapedKind::MemRef {
            return None;
        }
        let dims: Vec<u64> = s.shape.as_deref()?.iter().map(|d| match d {
            Dim::Static(n) => u64::try_from(*n).ok(),
            _ => None,
        }).collect::<Option<_>>()?;
        let n: u64 = dims.iter().product();
        if n > 16 || n == 1 {
            return None;
        }
        let mut out = BTreeMap::new();
        for k in 0..n {
            let mut c = vec![0; dims.len()];
            let mut r = k;
            for (i, d) in dims.iter().enumerate().rev() {
                c[i] = r % d;
                r /= d;
            }
            out.insert(Index::Coords(c), mlircontext::IntoStatic::into_static((*s.elem).clone()));
        }
        return Some(out);
    }
    match agg(t)? {
        Agg::Struct { fields, .. } if !fields.is_empty() => Some(fields.into_iter().enumerate().map(|(i, f)| (Index::Field(i as u32), f)).collect()),
        Agg::Array { n, elem } if n <= 16 => Some((0..n as u32).map(|i| (Index::Field(i), elem.clone())).collect()),
        _ => None,
    }
}

// ---------------------------------------------------------------- 常量

fn const_int(ssa: &SsaCfg<'_>, v: ValueId) -> Option<i64> {
    let lit = |a: &Attribute<'_>| match a {
        Attribute::Int { lit, .. } => lit.trim().parse::<i64>().ok(),
        Attribute::Bool(b) => Some(i64::from(*b)),
        _ => None,
    };
    if let Some(c) = ssa.value(v).defining::<llvm::ConstantOp>() {
        return lit(&c.value);
    }
    ssa.value(v).defining::<arith::Constant>().and_then(|c| lit(&c.value))
}

fn truthy(a: &Attribute<'_>) -> bool {
    match a {
        Attribute::Bool(b) => *b,
        Attribute::Int { lit, .. } => lit.trim() != "0" && lit.trim() != "false",
        _ => false,
    }
}

fn attr_int(a: &Attribute<'_>) -> Option<i64> {
    match a {
        Attribute::Int { lit, .. } => lit.trim().parse().ok(),
        _ => None,
    }
}

/// `getelementptr` 的常量下标（有动态下标为 `None`）
fn gep_indices(g: &llvm::GEPOp) -> Option<Vec<i64>> {
    let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
    let v: Vec<i64> = values.iter().map(|x| x.trim().parse::<i64>().ok()).collect::<Option<_>>()?;
    (!v.contains(&(i64::from(i32::MIN)))).then_some(v)
}

fn gep_elem(g: &llvm::GEPOp) -> Option<&Type<'static>> {
    match &g.elem_type {
        Attribute::Type(t) => Some(t),
        _ => None,
    }
}

/// `getelementptr` 相对基址的字节偏移（上游 `gepToByteOffset`）
fn gep_offset(g: &llvm::GEPOp) -> Option<u64> {
    let idx = gep_indices(g)?;
    if idx.iter().any(|&i| i < 0) {
        return None;
    }
    let mut cur = gep_elem(g)?.clone();
    let mut off = idx[0] as u64 * size_of(&cur)?;
    for &i in &idx[1..] {
        let i = i as u64;
        match agg(&cur)? {
            Agg::Array { elem, .. } => {
                off += i * size_of(&elem)?;
                cur = elem;
            }
            Agg::Struct { packed, fields } => {
                let f = fields.get(usize::try_from(i).ok()?)?;
                for b in &fields[..i as usize] {
                    if !packed {
                        off = align_to(off, layout(b)?.1);
                    }
                    off += size_of(b)?;
                }
                if !packed {
                    off = align_to(off, layout(f)?.1);
                }
                cur = f.clone();
            }
        }
    }
    Some(off)
}

/// 下标全是 0
fn gep_all_zero(g: &llvm::GEPOp) -> bool {
    g.dynamic_indices.is_empty() && gep_indices(g).is_some_and(|v| v.iter().all(|&i| i == 0))
}

/// 访问落在槽的哪个子元素、子元素里的偏移（上游 `getSubslotAccessInfo`）
fn subslot_access(slot: &Slot, off: u64) -> Option<(u32, u64)> {
    const GEP_LIMIT: u64 = 1 << 29;
    if off >= size_of(&slot.elem)? {
        return None;
    }
    match agg(&slot.elem)? {
        Agg::Array { n, elem } => {
            let es = size_of(&elem)?;
            let i = off / es;
            (i < GEP_LIMIT && i < n).then(|| (i as u32, off - i * es))
        }
        Agg::Struct { packed, fields } => {
            let mut start = 0;
            for (i, f) in fields.iter().enumerate() {
                let (s, a) = layout(f)?;
                if !packed {
                    start = align_to(start, a);
                    if off < start {
                        return None;
                    }
                }
                if off < start + s {
                    return ((i as u64) < GEP_LIMIT).then(|| (i as u32, off - start));
                }
                start += s;
            }
            None
        }
    }
}

// ---------------------------------------------------------------- 分析

/// 只能在界内被访问的指针（上游 `MemorySlot`，元素类型只记字节数）
struct Safe {
    ptr: ValueId,
    size: u64,
}

/// 拆一个槽要做的事（上游 `MemorySlotDestructuringInfo`）
struct Info {
    used: BTreeSet<Index>,
    /// 挡路的 op → 挡路的操作数序号
    blocking: BTreeMap<OpId, BTreeSet<usize>>,
    accessors: Vec<OpId>,
}

fn slot_of(ssa: &SsaCfg<'_>, a: OpId) -> Option<Slot> {
    if let Some(x) = ssa.op(a).get::<llvm::AllocaOp>() {
        if const_int(ssa, x.array_size) != Some(1) {
            return None;
        }
        let Attribute::Type(elem) = &x.elem_type else { return None };
        let subs = subelements(elem)?;
        return Some(Slot { ptr: ssa.op(a).results()[0], elem: elem.clone(), subs });
    }
    let x = ssa.op(a).get::<memref::AllocaOp>()?;
    let subs = subelements(&x.memref)?;
    Some(Slot { ptr: ssa.op(a).results()[0], elem: x.memref.clone(), subs })
}

/// memset / memcpy 一类：写的范围一定在槽里（上游 `definitelyWritesOnlyWithinSlot`）
fn writes_within(ssa: &SsaCfg<'_>, dst: ValueId, len: Option<u64>, ptr: ValueId, size: u64) -> bool {
    is_llvm_ptr(ssa.value(ptr).ty()) && dst == ptr && len.is_some_and(|l| l <= size)
}

/// 内存内建的（目的，源，长度，volatile）；不是为 `None`
fn mem_intr(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ValueId, Option<ValueId>, Option<u64>, bool)> {
    let op = ssa.op(o);
    let len = |v: ValueId| const_int(ssa, v).and_then(|l| u64::try_from(l).ok());
    if let Some(x) = op.get::<llvm::MemsetOp>() {
        Some((x.dst, None, len(x.len), truthy(&x.is_volatile)))
    } else if let Some(x) = op.get::<llvm::MemsetInlineOp>() {
        Some((x.dst, None, attr_int(&x.len).and_then(|l| u64::try_from(l).ok()), truthy(&x.is_volatile)))
    } else if let Some(x) = op.get::<llvm::MemcpyOp>() {
        Some((x.dst, Some(x.src), len(x.len), truthy(&x.is_volatile)))
    } else if let Some(x) = op.get::<llvm::MemcpyInlineOp>() {
        Some((x.dst, Some(x.src), attr_int(&x.len).and_then(|l| u64::try_from(l).ok()), truthy(&x.is_volatile)))
    } else if let Some(x) = op.get::<llvm::MemmoveOp>() {
        Some((x.dst, Some(x.src), len(x.len), truthy(&x.is_volatile)))
    } else {
        None
    }
}

/// memref 访问的常量下标；越界或不是常量为 `None`
fn memref_index(ssa: &SsaCfg<'_>, mem: ValueId, indices: &[ValueId]) -> Option<Index> {
    let Type::Shaped(s) = ssa.value(mem).ty() else { return None };
    let shape = s.shape.as_deref()?;
    if shape.len() != indices.len() {
        return None;
    }
    let mut c = Vec::new();
    for (&i, d) in indices.iter().zip(shape) {
        let Dim::Static(n) = d else { return None };
        let k = u64::try_from(const_int(ssa, i)?).ok()?;
        if k >= u64::try_from(*n).ok()? {
            return None;
        }
        c.push(k);
    }
    Some(Index::Coords(c))
}

/// accessor 能否改接到子槽（上游 `canRewire`）
fn can_rewire(ssa: &SsaCfg<'_>, o: OpId, slot: &Slot, used: &mut BTreeSet<Index>, safe: &mut Vec<Safe>) -> bool {
    let op = ssa.op(o);
    let sub0 = || slot.subs.get(&Index::Field(0)).and_then(size_of);
    if let Some(g) = op.get::<llvm::GEPOp>() {
        if !is_llvm_ptr(ssa.value(g.base).ty()) || g.base != slot.ptr || !g.dynamic_indices.is_empty() {
            return false;
        }
        let Some((i, off)) = gep_offset(&g).and_then(|off| subslot_access(slot, off)) else { return false };
        let Some(size) = slot.subs.get(&Index::Field(i)).and_then(size_of) else { return false };
        used.insert(Index::Field(i));
        safe.push(Safe { ptr: op.results()[0], size: size - off });
        return true;
    }
    if let Some(l) = op.get::<llvm::LoadOp>() {
        if l.volatile_ {
            return false;
        }
        let ok = matches!((sub0(), size_of(ssa.value(op.results()[0]).ty())), (Some(s), Some(a)) if a <= s);
        if ok {
            used.insert(Index::Field(0));
        }
        return ok;
    }
    if let Some(s) = op.get::<llvm::StoreOp>() {
        if s.volatile_ || s.value == slot.ptr {
            return false;
        }
        let ok = matches!((sub0(), size_of(ssa.value(s.value).ty())), (Some(t), Some(a)) if a <= t);
        if ok {
            used.insert(Index::Field(0));
        }
        return ok;
    }
    if let Some((dst, src, len, volatile)) = mem_intr(ssa, o) {
        let all_fields = slot.subs.keys().all(|k| matches!(k, Index::Field(_)));
        if volatile || slot.subs.is_empty() || !all_fields {
            return false;
        }
        let Some(size) = size_of(&slot.elem) else { return false };
        return match src {
            None => ext(&slot.elem).is_some_and(|(n, _)| n.starts_with("llvm.")) && writes_within(ssa, dst, len, slot.ptr, size),
            Some(src) => {
                if dst == src || len != Some(size) {
                    return false;
                }
                if src == slot.ptr {
                    used.extend(slot.subs.keys().cloned());
                }
                true
            }
        };
    }
    if let Some(l) = op.get::<memref::LoadOp>() {
        if l.memref != slot.ptr {
            return false;
        }
        let Some(i) = memref_index(ssa, l.memref, &l.indices) else { return false };
        used.insert(i);
        return true;
    }
    if let Some(s) = op.get::<memref::StoreOp>() {
        if s.memref != slot.ptr || s.value == slot.ptr {
            return false;
        }
        let Some(i) = memref_index(ssa, s.memref, &s.indices).filter(|i| slot.subs.contains_key(i)) else { return false };
        used.insert(i);
        return true;
    }
    false
}

/// 对必须界内访问的指针 `slot`，使用者 `o` 的访问是否安全（上游 `ensureOnlySafeAccesses`）
fn only_safe(ssa: &SsaCfg<'_>, o: OpId, slot: &Safe, safe: &mut Vec<Safe>) -> bool {
    let op = ssa.op(o);
    if let Some(l) = op.get::<llvm::LoadOp>() {
        return l.addr != slot.ptr || size_of(ssa.value(op.results()[0]).ty()).is_some_and(|a| a <= slot.size);
    }
    if let Some(s) = op.get::<llvm::StoreOp>() {
        return s.addr != slot.ptr || size_of(ssa.value(s.value).ty()).is_some_and(|a| a <= slot.size);
    }
    if let Some(g) = op.get::<llvm::GEPOp>() {
        if g.base != slot.ptr {
            return true;
        }
        if !g.dynamic_indices.is_empty() {
            return false;
        }
        let Some(off) = gep_offset(&g).filter(|&off| off < slot.size) else { return false };
        safe.push(Safe { ptr: op.results()[0], size: slot.size - off });
        return true;
    }
    if let Some((dst, _, len, _)) = mem_intr(ssa, o) {
        return writes_within(ssa, dst, len, slot.ptr, slot.size);
    }
    false
}

/// 挡路的 op 能否把这些使用去掉；能时把要连带去掉的使用（结果的使用）放进 `more`（上游 `canUsesBeRemoved`）
fn can_remove(ssa: &SsaCfg<'_>, o: OpId, blocking: &BTreeSet<usize>, more: &mut Vec<(OpId, usize)>) -> bool {
    let op = ssa.op(o);
    let forward = |more: &mut Vec<(OpId, usize)>| {
        for &r in op.results() {
            more.extend(ssa.value(r).uses().iter().map(|u| (u.op, u.index as usize)));
        }
        true
    };
    if op.is::<llvm::BitcastOp>() || op.is::<llvm::AddrSpaceCastOp>() || op.is::<llvm::LaunderInvariantGroupOp>() || op.is::<llvm::StripInvariantGroupOp>() {
        return forward(more);
    }
    if let Some(g) = op.get::<llvm::GEPOp>() {
        return gep_all_zero(&g) && forward(more);
    }
    if op.is::<llvm::LifetimeStartOp>() || op.is::<llvm::LifetimeEndOp>() || op.is::<llvm::InvariantStartOp>() || op.is::<llvm::InvariantEndOp>() || op.is::<llvm::DbgDeclareOp>() {
        return true;
    }
    if op.is::<llvm::DbgValueOp>() {
        return blocking.len() == 1 && blocking.contains(&0);
    }
    false
}

/// 从 `ptr` 出发经结果的使用能到的 op，按拓扑序（定义在前）
fn forward_slice(ssa: &SsaCfg<'_>, ptr: ValueId) -> Vec<OpId> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<OpId> = ssa.value(ptr).uses().iter().map(|u| u.op).collect();
    while let Some(o) = stack.pop() {
        if !seen.insert(o) {
            continue;
        }
        for &r in ssa.op(o).results() {
            stack.extend(ssa.value(r).uses().iter().map(|u| u.op));
        }
    }
    topo(ssa, seen.into_iter().collect())
}

/// 按依赖排序（操作数由集合里别的 op 定义的排在它们后面），其余按程序顺序
fn topo(ssa: &SsaCfg<'_>, ops: Vec<OpId>) -> Vec<OpId> {
    let set: BTreeSet<OpId> = ops.iter().copied().collect();
    let mut done = BTreeSet::new();
    let mut out = Vec::new();
    let mut pending = ops;
    while !pending.is_empty() {
        let before = out.len();
        pending.retain(|&o| {
            let ready = ssa.op(o).preorder().all(|x| ssa.op(x).operands().iter().all(|&v| ssa.value(v).defining_op().is_none_or(|d| d == o || !set.contains(&d) || done.contains(&d))));
            if ready {
                done.insert(o);
                out.push(o);
            }
            !ready
        });
        if out.len() == before {
            out.append(&mut pending);
        }
    }
    out
}

/// 拆槽前的分析（上游 `computeDestructuringInfo`）
fn info(ssa: &SsaCfg<'_>, slot: &Slot) -> Option<Info> {
    if ssa.value(slot.ptr).uses().is_empty() {
        return None;
    }
    let mut info = Info { used: BTreeSet::new(), blocking: BTreeMap::new(), accessors: Vec::new() };
    let mut safe = Vec::new();
    for u in ssa.value(slot.ptr).uses() {
        if can_rewire(ssa, u.op, slot, &mut info.used, &mut safe) {
            info.accessors.push(u.op);
        } else {
            info.blocking.entry(u.op).or_default().insert(u.index as usize);
        }
    }
    let mut visited = BTreeSet::new();
    while let Some(s) = safe.pop() {
        for u in ssa.value(s.ptr).uses() {
            if !visited.insert((u.op, u.index)) {
                continue;
            }
            if !only_safe(ssa, u.op, &s, &mut safe) {
                info.blocking.entry(u.op).or_default().insert(u.index as usize);
            }
        }
    }
    for user in forward_slice(ssa, slot.ptr) {
        let Some(b) = info.blocking.get(&user).cloned() else { continue };
        let mut more = Vec::new();
        if !can_remove(ssa, user, &b, &mut more) {
            return None;
        }
        for (o, i) in more {
            info.blocking.entry(o).or_default().insert(i);
        }
    }
    Some(info)
}

// ---------------------------------------------------------------- 改写

fn int_attr(v: u64, ty: Type<'static>) -> Attribute<'static> {
    Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(ty) }
}

fn i32_indices(v: &[i64]) -> Attribute<'static> {
    Attribute::DenseArray { ty: Type::int(32), values: v.iter().map(|i| Str::from(alloc::format!("{i}"))).collect() }
}

/// 拆一个槽（上游 `destructureSlot`）：返回新的分配
fn destructure(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, a: OpId, slot: &Slot, info: &Info) -> Vec<OpId> {
    // 子槽：按下标顺序建在原分配之后
    let mut subs: BTreeMap<Index, (ValueId, Type<'static>)> = BTreeMap::new();
    let mut news = Vec::new();
    let mut at = a;
    for i in &info.used {
        let Some(ty) = slot.subs.get(i).cloned() else { continue };
        let o = if let Some(x) = ssa.op(a).get::<llvm::AllocaOp>() {
            let res = mlircontext::IntoStatic::into_static(ssa.value(slot.ptr).ty().clone());
            Build::new(ssa, cx.dialects()).op(&llvm::AllocaOp { array_size: x.array_size, elem_type: Attribute::Type(ty.clone()), res, ..Default::default() }, At::After(at))
        } else {
            let mt = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: alloc::boxed::Box::new(ty.clone()), extras: Vec::new() }));
            Build::new(ssa, cx.dialects()).op(&memref::AllocaOp { memref: mt, ..Default::default() }, At::After(at))
        };
        at = o;
        news.push(o);
        subs.insert(i.clone(), (ssa.op(o).results()[0], ty));
    }
    let mut users: Vec<OpId> = info.blocking.keys().copied().collect();
    users.extend(info.accessors.iter().copied());
    users.sort_unstable();
    users.dedup();
    let order = topo(ssa, users);
    let mut erase = Vec::new();
    for &o in order.iter().rev() {
        let delete = if info.accessors.contains(&o) { rewire(cx, ssa, o, slot, &subs) } else { remove_blocking(cx, ssa, o) };
        if delete {
            erase.push(o);
        }
    }
    for o in erase {
        ssa.op_mut(o).erase();
    }
    ssa.op_mut(a).erase();
    news
}

/// 去掉挡路的使用；返回要不要删这个 op（上游 `removeBlockingUses`）
fn remove_blocking(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, o: OpId) -> bool {
    if let Some(d) = ssa.op(o).get::<llvm::DbgValueOp>() {
        let ty = mlircontext::IntoStatic::into_static(ssa.value(d.value).ty().clone());
        let u = Build::new(ssa, cx.dialects()).value(&llvm::UndefOp { res: ty, ..Default::default() }, At::Before(o));
        ssa.op_mut(o).set_operand(0, u);
        return false;
    }
    true
}

/// 改接到子槽；返回要不要删这个 op（上游 `rewire`）
fn rewire(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, o: OpId, slot: &Slot, subs: &BTreeMap<Index, (ValueId, Type<'static>)>) -> bool {
    if let Some(g) = ssa.op(o).get::<llvm::GEPOp>() {
        let (i, off) = gep_offset(&g).and_then(|off| subslot_access(slot, off)).expect("checked in can_rewire");
        let (ptr, _) = subs[&Index::Field(i)];
        let res = ssa.op(o).results()[0];
        let new = if off == 0 {
            ptr
        } else {
            let gep = llvm::GEPOp { base: ptr, raw_constant_indices: i32_indices(&[off as i64]), elem_type: Attribute::Type(Type::int(8)), no_wrap_flags: g.no_wrap_flags.clone(), res: g.res.clone(), ..Default::default() };
            Build::new(ssa, cx.dialects()).value(&gep, At::Before(o))
        };
        ssa.value_mut(res).replace_all_uses(new);
        return true;
    }
    if ssa.op(o).is::<llvm::LoadOp>() {
        ssa.op_mut(o).set_operand(0, subs[&Index::Field(0)].0);
        return false;
    }
    if ssa.op(o).is::<llvm::StoreOp>() {
        ssa.op_mut(o).set_operand(1, subs[&Index::Field(0)].0);
        return false;
    }
    if let Some(l) = ssa.op(o).get::<memref::LoadOp>() {
        let i = memref_index(ssa, l.memref, &l.indices).expect("checked in can_rewire");
        let new = memref::LoadOp { memref: subs[&i].0, indices: Vec::new(), ..l.clone() };
        let res = ssa.op(o).results()[0];
        let v = Build::new(ssa, cx.dialects()).value(&new, At::Before(o));
        ssa.value_mut(res).replace_all_uses(v);
        return true;
    }
    if let Some(s) = ssa.op(o).get::<memref::StoreOp>() {
        let i = memref_index(ssa, s.memref, &s.indices).expect("checked in can_rewire");
        let new = memref::StoreOp { memref: subs[&i].0, indices: Vec::new(), ..s.clone() };
        Build::new(ssa, cx.dialects()).op(&new, At::Before(o));
        return true;
    }
    let Some((dst, src, len, _)) = mem_intr(ssa, o) else { return false };
    let Some(len) = len else { return true };
    match src {
        None => memset_rewire(cx, ssa, o, slot, subs, len),
        Some(src) => memcpy_rewire(cx, ssa, o, slot, subs, dst, src),
    }
    true
}

/// memset 按子槽切开（上游 `memsetRewire`）
fn memset_rewire(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, o: OpId, slot: &Slot, subs: &BTreeMap<Index, (ValueId, Type<'static>)>, len: u64) {
    let packed = matches!(agg(&slot.elem), Some(Agg::Struct { packed: true, .. }));
    let mut covered = 0;
    for (i, ty) in &slot.subs {
        let Some((size, align)) = layout(ty) else { return };
        if !packed {
            covered = align_to(covered, align);
        }
        if covered >= len {
            break;
        }
        if let Some(&(ptr, _)) = subs.get(i) {
            let n = (len - covered).min(size);
            if let Some(m) = ssa.op(o).get::<llvm::MemsetOp>() {
                let lt = mlircontext::IntoStatic::into_static(ssa.value(m.len).ty().clone());
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: int_attr(n, lt.clone()), res: lt, ..Default::default() }, At::Before(o));
                Build::new(ssa, cx.dialects()).op(&llvm::MemsetOp { dst: ptr, len: c, ..m.clone() }, At::Before(o));
            } else if let Some(m) = ssa.op(o).get::<llvm::MemsetInlineOp>() {
                let lt = match &m.len {
                    Attribute::Int { ty: Some(t), .. } => t.clone(),
                    _ => Type::int(64),
                };
                Build::new(ssa, cx.dialects()).op(&llvm::MemsetInlineOp { dst: ptr, len: int_attr(n, lt), ..m.clone() }, At::Before(o));
            }
        }
        covered += size;
    }
}

/// memcpy / memmove 按子槽切开（只处理整个槽的复制；上游 `memcpyRewire`）
fn memcpy_rewire(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, o: OpId, slot: &Slot, subs: &BTreeMap<Index, (ValueId, Type<'static>)>, dst: ValueId, src: ValueId) {
    let is_dst = dst == slot.ptr;
    let other = if is_dst { src } else { dst };
    let ptr_ty = mlircontext::IntoStatic::into_static(ssa.value(slot.ptr).ty().clone());
    for (i, (sub, ty)) in subs {
        let Index::Field(k) = i else { continue };
        let gep = llvm::GEPOp { base: other, raw_constant_indices: i32_indices(&[0, i64::from(*k)]), elem_type: Attribute::Type(slot.elem.clone()), res: ptr_ty.clone(), ..Default::default() };
        let p = Build::new(ssa, cx.dialects()).value(&gep, At::Before(o));
        let (d, s) = if is_dst { (*sub, p) } else { (p, *sub) };
        let n = size_of(ty).unwrap_or(0);
        if let Some(m) = ssa.op(o).get::<llvm::MemcpyOp>() {
            let lt = mlircontext::IntoStatic::into_static(ssa.value(m.len).ty().clone());
            let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: int_attr(n, lt.clone()), res: lt, ..Default::default() }, At::Before(o));
            Build::new(ssa, cx.dialects()).op(&llvm::MemcpyOp { dst: d, src: s, len: c, ..m.clone() }, At::Before(o));
        } else if let Some(m) = ssa.op(o).get::<llvm::MemmoveOp>() {
            let lt = mlircontext::IntoStatic::into_static(ssa.value(m.len).ty().clone());
            let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: int_attr(n, lt.clone()), res: lt, ..Default::default() }, At::Before(o));
            Build::new(ssa, cx.dialects()).op(&llvm::MemmoveOp { dst: d, src: s, len: c, ..m.clone() }, At::Before(o));
        } else if let Some(m) = ssa.op(o).get::<llvm::MemcpyInlineOp>() {
            let lt = match &m.len {
                Attribute::Int { ty: Some(t), .. } => t.clone(),
                _ => Type::int(64),
            };
            Build::new(ssa, cx.dialects()).op(&llvm::MemcpyInlineOp { dst: d, src: s, len: int_attr(n, lt), ..m.clone() }, At::Before(o));
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        ds.add(dialect!(Arith));
        ds.add(dialect!(Memref));
        ds.add(dialect!(Func));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(Sroa::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 多层：结构体里的结构体里的数组，最后只剩一个 i32 的槽
    #[test]
    fn multi_level() {
        let src = r#"llvm.func @f() -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i32, f64, struct<"bar", (i8, array<10 x array<10 x i32>>, i8)>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
  %2 = llvm.getelementptr inbounds %1[0, 2, 1, 5] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"foo", (i32, f64, struct<"bar", (i8, array<10 x array<10 x i32>>, i8)>)>
  %3 = llvm.getelementptr inbounds %2[0, 8] : (!llvm.ptr) -> !llvm.ptr, !llvm.array<10 x i32>
  %4 = llvm.load %3 : !llvm.ptr -> i32
  llvm.return %4 : i32
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.alloca %0 x i32 : (i32) -> !llvm.ptr"), "{got}");
        assert_eq!(got.matches("llvm.alloca").count(), 1, "{got}");
        assert!(!got.contains("getelementptr"), "{got}");
    }

    /// 落在填充里的访问、动态下标、指针被存出去：不拆
    #[test]
    fn not_destructured() {
        let src = r#"llvm.func @f(%arg: i16, %i: i32, %q: !llvm.ptr) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i16, i32)> : (i32) -> !llvm.ptr
  %2 = llvm.getelementptr %1[2] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %arg, %2 : i16, !llvm.ptr
  %3 = llvm.alloca %0 x !llvm.array<4 x i32> : (i32) -> !llvm.ptr
  %4 = llvm.getelementptr %3[0, %i] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.array<4 x i32>
  llvm.store %i, %4 : i32, !llvm.ptr
  %5 = llvm.alloca %0 x !llvm.array<4 x i32> : (i32) -> !llvm.ptr
  llvm.store %5, %q : !llvm.ptr, !llvm.ptr
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.alloca").count(), 3, "{got}");
    }

    /// memref：常量下标的访问拆成标量槽
    #[test]
    fn memref() {
        let src = r#"func.func @f(%v: i32) -> i32 {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %a = memref.alloca() : memref<2xi32>
  memref.store %v, %a[%c0] : memref<2xi32>
  %r = memref.load %a[%c1] : memref<2xi32>
  return %r : i32
}
"#;
        let got = run(src);
        assert_eq!(got.matches("memref.alloca() : memref<i32>").count(), 2, "{got}");
        assert!(got.contains("memref.load %") && !got.contains("memref<2xi32>"), "{got}");
    }

    /// 整个复制按用到的字段切开；lifetime 这类挡路的使用删掉
    #[test]
    fn memcpy_and_lifetime() {
        let src = r#"llvm.func @f(%other: !llvm.ptr) -> i32 {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %len = llvm.mlir.constant(8 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<(i32, i32)> : (i32) -> !llvm.ptr
  llvm.intr.lifetime.start %1 : !llvm.ptr
  "llvm.intr.memcpy"(%1, %other, %len) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
  %2 = llvm.getelementptr %1[0, 1] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(i32, i32)>
  %3 = llvm.load %2 : !llvm.ptr -> i32
  llvm.return %3 : i32
}
"#;
        let got = run(src);
        // 只读了第 1 个字段：只留这个子槽，复制也只复制它
        assert_eq!(got.matches("llvm.alloca").count(), 1, "{got}");
        assert_eq!(got.matches("llvm.intr.memcpy").count(), 1, "{got}");
        assert!(got.contains("llvm.getelementptr %arg0[0, 1]") && !got.contains("lifetime"), "{got}");
    }
}

//! 从 llvm 方言选指令（`llvm_to_riscv`、`llvm_to_aarch64`）共用的部分，不是 pass：
//!
//! - llvm 类型在 64 位目标（LP64，RV64 与 AArch64 相同）上的布局（自然对齐，同 `e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`）：
//!   大小、对齐、结构体字段偏移，供 `getelementptr` 算偏移。llvm 的数组 / 结构体类型在 [`Type::Extended`] 里存的是原文
//!   （`<4 x i32>`、`<(i32, ptr)>`），这里自己读。
//! - 整数常量的读法与按位宽规范化、`switch` 的分支值、沿 `insertvalue` 链取结构体字段。
//! - 函数头：有函数体的 `llvm.func` 换成 `func.func`（返回值走寄存器，签名只有参数），声明删掉。

use alloc::boxed::Box;
use alloc::vec::Vec;

use alloc::string::String;

use mlircontext::{Attribute, BlockId, FloatKind, FunctionType, IntoStatic, OpId, RegionId, Type, ValueId};
use mlirformat::dialects::{func, llvm};
use mlirformat::{At, SsaCfg};

use crate::{PassCx, Rewriter};

/// 窄整数过调用边界时由产生它的一方（实参是调用方，返回值是被调方）做的扩展：参数属性 `llvm.zeroext` / `llvm.signext`。
/// LLVM 在每个目标上都按它扩展，它编的另一方也就当成已扩展的来用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum NarrowExt {
    #[default]
    None,
    Zero,
    Sign,
}

impl NarrowExt {
    /// 参数属性 `attrs`（`arg_attrs` / `res_attrs`）里第 `i` 个的
    pub(super) fn of(attrs: Option<&Attribute<'_>>, i: usize) -> Self {
        if has_attr(attrs, i, "llvm.zeroext") {
            Self::Zero
        } else if has_attr(attrs, i, "llvm.signext") {
            Self::Sign
        } else {
            Self::None
        }
    }

    /// 前 `n` 个参数的
    pub(super) fn all(attrs: Option<&Attribute<'_>>, n: usize) -> Vec<Self> {
        (0..n).map(|i| Self::of(attrs, i)).collect()
    }

    /// `llvm.return`（`op`）所在函数的返回值的
    pub(super) fn of_return(ssa: &SsaCfg<'_>, op: OpId) -> Self {
        let f = ssa.op(op).parent_op().and_then(|f| ssa.op(f).get::<llvm::LLVMFuncOp>());
        Self::of(f.and_then(|f| f.res_attrs).as_ref(), 0)
    }
}

/// 参数属性 `attrs` 里第 `i` 个带属性 `name`
pub(super) fn has_attr(attrs: Option<&Attribute<'_>>, i: usize, name: &str) -> bool {
    let Some(Attribute::Array(dicts)) = attrs else { return false };
    matches!(dicts.get(i), Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
}

/// 能算布局的 llvm 类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ty {
    Int(u32),
    /// 半精度（`f16` / `bf16`）
    Half,
    F32,
    F64,
    Ptr,
    /// 32 位目标（RV32）的指针
    Ptr32,
    Array(u64, Box<Ty>),
    Struct { packed: bool, fields: Vec<Ty> },
}

impl Ty {
    /// 从 IR 里的类型取；不认识的为 `None`
    pub(in crate::passes) fn of(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Integer { width, .. } => Some(Self::Int(*width)),
            Type::Index => Some(Self::Int(64)),
            Type::Float(FloatKind::F16 | FloatKind::BF16) => Some(Self::Half),
            Type::Float(FloatKind::F32) => Some(Self::F32),
            Type::Float(FloatKind::F64) => Some(Self::F64),
            Type::Extended(e) => {
                let body = e.body.as_deref().unwrap_or("");
                match &*e.name {
                    "llvm.ptr" => Some(Self::Ptr),
                    "llvm.array" | "llvm.struct" => Self::parse(&alloc::format!("!{}{body}", e.name)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 同 [`Ty::of`]，指针宽 `P::BITS`：32 时指针为 [`Ty::Ptr32`]、`index` 为 `i32`（同 `e-m:e-p:32:32-i64:64-n32-S128`）
    pub(crate) fn of_xlen<P: crate::PtrWidth>(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Index => Some(Self::Int(P::BITS)),
            _ if P::BITS == 32 => Some(Self::of(t)?.ptr32()),
            _ => Self::of(t),
        }
    }

    /// 指针都换成 [`Ty::Ptr32`]
    /// 指针 `bits` 位时的布局（32 位见 [`Ty::ptr32`]）
    pub(in crate::passes) fn with_ptr_bits(self, bits: u32) -> Self {
        if bits == 32 { self.ptr32() } else { self }
    }

    pub(in crate::passes) fn ptr32(self) -> Self {
        match self {
            Self::Ptr => Self::Ptr32,
            Self::Array(n, e) => Self::Array(n, Box::new(e.ptr32())),
            Self::Struct { packed, fields } => Self::Struct { packed, fields: fields.into_iter().map(Self::ptr32).collect() },
            t => t,
        }
    }

    /// 读类型原文（`i32`、`f64`、`ptr`、`!llvm.ptr`、`!llvm.array<4 x i32>`、`!llvm.struct<packed (i8, i32)>`）
    pub(in crate::passes) fn parse(s: &str) -> Option<Self> {
        let mut p = Reader { s, pos: 0 };
        let t = p.ty()?;
        p.ws();
        (p.pos == s.len()).then_some(t)
    }

    /// 标量的 llvm 类型（`Ptr32` 也是 `!llvm.ptr`，半精度一律 `f16`：只当位样式用）；聚合为 `None`
    pub(in crate::passes) fn ir(&self) -> Option<Type<'static>> {
        let text = match self {
            Self::Int(w) => alloc::format!("i{w}"),
            Self::Half => String::from("f16"),
            Self::F32 => String::from("f32"),
            Self::F64 => String::from("f64"),
            Self::Ptr | Self::Ptr32 => String::from("!llvm.ptr"),
            Self::Array(..) | Self::Struct { .. } => return None,
        };
        Some(mlirformat::Cursor::fixed_type(&text))
    }

    /// 栈槽（`llvm.alloca` 一个元素）的（字节数，自然对齐）：[`Ty`] 认得的类型，以及道宽是整字节的定长向量（SROA 分出、没能
    /// 提升的向量槽；对齐为整个向量的大小）。道不是整字节的（`i1` 掩码）内存里是压紧的，不认
    pub(in crate::passes) fn slot<P: crate::PtrWidth>(t: &Type<'_>) -> Option<(u64, u64)> {
        let Some((n, elem)) = crate::alias::fixed_vector(t) else {
            let t = Self::of_xlen::<P>(t)?;
            return Some((t.size(), t.align()));
        };
        let elem = Self::of_xlen::<P>(elem)?;
        if matches!(elem, Self::Int(w) if u64::from(w) != elem.size() * 8) {
            return None;
        }
        let size = (n * elem.size()).next_power_of_two();
        Some((size, size))
    }

    /// 占的字节数（含尾部填充）
    pub(crate) fn size(&self) -> u64 {
        match self {
            Self::Int(w) => u64::from(w.div_ceil(8)).next_power_of_two(),
            Self::Half => 2,
            Self::F32 | Self::Ptr32 => 4,
            Self::F64 | Self::Ptr => 8,
            Self::Array(n, e) => n * e.size(),
            Self::Struct { packed, fields } => Self::layout(fields, *packed).map_or(0, |l| l.size),
        }
    }

    /// 对齐（字节）
    pub(crate) fn align(&self) -> u64 {
        match self {
            Self::Int(_) | Self::Half | Self::F32 | Self::F64 | Self::Ptr | Self::Ptr32 => self.size().min(16),
            Self::Array(_, e) => e.align(),
            Self::Struct { packed, fields } => Self::layout(fields, *packed).map_or(1, |l| l.align),
        }
    }

    /// 结构体第 `i` 个字段的偏移
    pub(crate) fn field_offset(&self, i: usize) -> Option<u64> {
        let Self::Struct { packed, fields } = self else { return None };
        Self::layout(fields, *packed)?.offsets.get(i).copied()
    }

    /// 结构体的字段排布（规则在别名层 `struct_layout`）
    fn layout(fields: &[Self], packed: bool) -> Option<crate::alias::StructLayout> {
        crate::alias::struct_layout(fields, packed, |f| Some((f.size(), f.align())))
    }

    /// 聚合类型里第 `i` 个元素的类型（数组任意 `i` 都是元素类型）
    pub(crate) fn element(&self, i: Option<usize>) -> Option<&Self> {
        match self {
            Self::Array(_, e) => Some(e),
            Self::Struct { fields, .. } => fields.get(i?),
            _ => None,
        }
    }
}

/// 类型原文的读取器
struct Reader<'s> {
    s: &'s str,
    pos: usize,
}

impl Reader<'_> {
    fn ws(&mut self) {
        let rest = &self.s[self.pos..];
        self.pos += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        if self.s[self.pos..].starts_with(t) {
            self.pos += t.len();
            true
        } else {
            false
        }
    }

    fn number(&mut self) -> Option<u64> {
        self.ws();
        let rest = &self.s[self.pos..];
        let n = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let v = rest[..n].parse().ok()?;
        self.pos += n;
        Some(v)
    }

    fn ty(&mut self) -> Option<Ty> {
        if self.eat("!llvm.ptr") || self.eat("ptr") {
            // 地址空间 `<1>` 不影响布局
            if self.eat("<") {
                self.number()?;
                self.eat(">").then_some(())?;
            }
            return Some(Ty::Ptr);
        }
        if self.eat("!llvm.array<") || self.eat("array<") {
            let n = self.number()?;
            self.eat("x").then_some(())?;
            let e = self.ty()?;
            self.eat(">").then_some(())?;
            return Some(Ty::Array(n, Box::new(e)));
        }
        if self.eat("!llvm.struct<") || self.eat("struct<") {
            // 有名字的结构体：`"struct.Node", (…)`（指针不带类型，不会自己引用自己）
            if self.eat("\"") {
                let end = self.s[self.pos..].find('"')?;
                self.pos += end + 1;
                self.eat(",").then_some(())?;
            }
            let packed = self.eat("packed");
            self.eat("(").then_some(())?;
            let mut fields = Vec::new();
            if !self.eat(")") {
                loop {
                    fields.push(self.ty()?);
                    if self.eat(")") {
                        break;
                    }
                    self.eat(",").then_some(())?;
                }
            }
            self.eat(">").then_some(())?;
            return Some(Ty::Struct { packed, fields });
        }
        if self.eat("f16") || self.eat("bf16") {
            return Some(Ty::Half);
        }
        if self.eat("f32") {
            return Some(Ty::F32);
        }
        if self.eat("f64") {
            return Some(Ty::F64);
        }
        if self.eat("i") {
            return Some(Ty::Int(u32::try_from(self.number()?).ok()?));
        }
        None
    }
}

/// 把 `v` 截到 `w` 位再按有符号解释（`i1` 按无符号：0 / 1）
pub(crate) const fn normalize(v: i64, w: u32) -> i64 {
    if w >= 64 {
        v
    } else if w == 1 {
        v & 1
    } else {
        (v << (64 - w)) >> (64 - w)
    }
}

/// `dense<..>` 原文里的一个整数（`42`、`-1`、`0x10`）
fn parse_int(lit: &str) -> Option<i64> {
    let lit = lit.trim();
    let (neg, body) = lit.strip_prefix('-').map_or((false, lit), |b| (true, b));
    let v = if let Some(h) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()? as i64
    } else {
        body.parse::<u64>().ok()? as i64
    };
    Some(if neg { v.wrapping_neg() } else { v })
}

/// 选指令前的准备：删掉代码生成时什么也不做的 op（`llvm.intr.experimental.noalias.scope.decl`，只给别名分析用，
/// 同 LLVM 选指令时丢掉），再排块（[`layout_blocks`]）
pub(super) fn prepare(ssa: &mut SsaCfg<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let dead: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| ssa.op(o).is::<llvm::NoAliasScopeDeclOp>()).collect();
    for o in dead {
        ssa.op_mut(o).erase();
    }
    sink_cmps(ssa, region);
    layout_blocks(ssa, region);
}

/// 比较下沉到使用它的块（同 LLVM CodeGenPrepare::sinkCmpExpression）：选指令逐块进行，比较和用它的条件跳转 / 与或链不在同一块时
/// 只能先物化成 0 / 1 再在用处重新判（deflate compress_inner：入口块的 `icmp` 与 `^bb12` 里的 `icmp` 再 `and` 给 `cond_br`，
/// 出 csinc + csinc + and + cbz）。每个别的块里的使用者在该块第一个使用者之前复制一份比较、改用它；原来的没人用了就删。
/// 只下沉给能直接吃标志的使用者（条件跳转 / select 的条件、i1 的与 / 或），其余的不下沉（见函数内说明）。
/// 用处所在的块被定义块支配，比较的操作数在那里一定可用
fn sink_cmps(ssa: &mut SsaCfg<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let cmps: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| ssa.op(o).is::<llvm::ICmpOp>()).collect();
    for c in cmps {
        let Some(home) = ssa.op(c).parent_block() else { continue };
        let res = ssa.op(c).result(0);
        // （块，该块里的使用：op、操作数下标）
        let mut by_block: Vec<(BlockId, Vec<(OpId, usize)>)> = Vec::new();
        for u in ssa.value(res).uses().to_vec() {
            let Some(ub) = ssa.op(u.op).parent_block() else { continue };
            if ub == home {
                continue;
            }
            // 只下沉给能直接吃标志的使用者：条件跳转的条件、select 的条件、i1 的与 / 或（通向条件跳转的链）。别的使用者
            // （zext、存、算术、当块参数传出去）下沉只会让比较的两个操作数一直活到那个块（第六十三轮 json Value::deserialize
            // 对不下沉多 str +17、ldr +17、拷贝 +9），比留一个 0 / 1 跨块还贵
            let user = ssa.op(u.op);
            let flags = (user.is::<llvm::CondBrOp>() && u.index == 0)
                || (user.is::<llvm::SelectOp>() && u.index == 0)
                || user.is::<llvm::AndOp>()
                || user.is::<llvm::OrOp>();
            if !flags {
                continue;
            }
            match by_block.iter_mut().find(|e| e.0 == ub) {
                Some(e) => e.1.push((u.op, u.index as usize)),
                None => by_block.push((ub, alloc::vec![(u.op, u.index as usize)])),
            }
        }
        for (b, us) in by_block {
            let Some(first) = ssa.block(b).ops().find(|o| us.iter().any(|&(x, _)| x == *o)) else { continue };
            let mut map = mlirformat::Mapping::new();
            let n = ssa.op_mut(c).clone_op(&mut map);
            ssa.op_mut(n).insert(At::Before(first));
            let nv = ssa.op(n).result(0);
            for (o, i) in us {
                ssa.op_mut(o).set_operand(i, nv);
            }
        }
        if !ssa.value(res).has_uses() {
            ssa.op_mut(c).erase();
        }
    }
}

/// 选指令前排块（选指令按"下一块"决定落空，见各目标的 `branch` / `jump`）：从入口起贪心地把一个后继接在后面——
/// 优先当前块为头的循环里的（循环体，让循环出口去跳；按支配树判断），其次原来的次序；以 `llvm.unreachable` 结尾的冷块（panic 等）放到最后。
/// 链断了就接原来次序里下一个还没排的块
pub(super) fn layout_blocks(ssa: &mut SsaCfg<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let n = blocks.len();
    if n < 3 {
        return;
    }
    // 块 → 序号表一次建好（不逐次线性找）
    let pos: mlircontext::IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
    let index = |b: BlockId| pos.get(&b).copied();
    let succs: Vec<Vec<usize>> = blocks
        .iter()
        .map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|&s| index(s)).collect()).unwrap_or_default())
        .collect();
    let cold: Vec<bool> = blocks.iter().map(|&b| ssa.block(b).ops().last().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>())).collect();
    // `llvm.invoke` 的正常后继：选出来的调用靠落空返回，须紧接在后（见各目标的 `invoke`）
    let normal: Vec<Option<usize>> = blocks
        .iter()
        .map(|&b| ssa.block(b).ops().last().and_then(|t| ssa.op(t).get::<llvm::InvokeOp>()).and_then(|i| index(i.normal_dest)))
        .collect();
    // 只能排在 invoke 所在块紧后面的块（正常去向）：链断了另起时不选它们，等 invoke 所在块排好再接上
    let mut follows = alloc::vec![false; n];
    for s in normal.iter().flatten() {
        follows[*s] = true;
    }
    // 支配树（Cooper–Harvey–Kennedy，按逆后序迭代）；块多时不算，免得平方的开销
    let small = n <= 2000;
    let mut rpo = Vec::with_capacity(n);
    if small {
        let mut seen = alloc::vec![false; n];
        let mut stack = alloc::vec![(0usize, 0usize)];
        seen[0] = true;
        while let Some(&mut (x, ref mut k)) = stack.last_mut() {
            if let Some(&y) = succs[x].get(*k) {
                *k += 1;
                if !seen[y] {
                    seen[y] = true;
                    stack.push((y, 0));
                }
            } else {
                rpo.push(x);
                stack.pop();
            }
        }
        rpo.reverse();
    }
    let mut num = alloc::vec![usize::MAX; n];
    for (k, &x) in rpo.iter().enumerate() {
        num[x] = k;
    }
    let mut preds: Vec<Vec<usize>> = alloc::vec![Vec::new(); n];
    for (x, ss) in succs.iter().enumerate() {
        for &y in ss {
            preds[y].push(x);
        }
    }
    let mut idom = alloc::vec![usize::MAX; n];
    if small {
        idom[0] = 0;
        let mut changed = true;
        while changed {
            changed = false;
            for &x in rpo.iter().skip(1) {
                let mut new = usize::MAX;
                for &p in &preds[x] {
                    if idom[p] == usize::MAX {
                        continue;
                    }
                    new = if new == usize::MAX {
                        p
                    } else {
                        let (mut a, mut c) = (p, new);
                        while a != c {
                            while num[a] > num[c] {
                                a = idom[a];
                            }
                            while num[c] > num[a] {
                                c = idom[c];
                            }
                        }
                        a
                    };
                }
                if new != usize::MAX && idom[x] != new {
                    idom[x] = new;
                    changed = true;
                }
            }
        }
    }
    let dominated = |mut x: usize, b: usize| -> bool {
        loop {
            if x == b {
                return true;
            }
            if x == 0 || idom[x] == usize::MAX {
                return false;
            }
            x = idom[x];
        }
    };
    // `s` 在以 `b` 为头的循环里：受 `b` 支配，且只经过受 `b` 支配的块能回到 `b`
    // （外层循环的出口要绕过支配 `b` 的外层循环头才回得来，不算）
    let in_loop = |s: usize, b: usize| -> bool {
        if !small || !dominated(s, b) {
            return false;
        }
        let mut seen = alloc::vec![false; n];
        let mut stack = alloc::vec![s];
        while let Some(x) = stack.pop() {
            if x == b {
                return true;
            }
            if core::mem::replace(&mut seen[x], true) || !dominated(x, b) {
                continue;
            }
            stack.extend(succs[x].iter().copied());
        }
        false
    };
    let mut placed = alloc::vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut cur = Some(0usize);
    while let Some(b) = cur {
        placed[b] = true;
        order.push(b);
        let cands: Vec<usize> = succs[b].iter().copied().filter(|&s| !placed[s] && !cold[s]).collect();
        let looping = if cands.len() > 1 { cands.iter().copied().find(|&s| in_loop(s, b)) } else { None };
        cur = normal[b]
            .filter(|&s| !placed[s])
            .or(looping)
            .or_else(|| cands.first().copied())
            .or_else(|| (0..n).find(|&i| !placed[i] && !cold[i] && !follows[i]))
            .or_else(|| (0..n).find(|&i| !placed[i] && !follows[i]))
            .or_else(|| (0..n).find(|&i| !placed[i]));
    }
    ssa.region_mut(region).reorder(order.iter().map(|&k| blocks[k]).collect());
}

/// `case_values`（`dense<[1, 2]> : vector<2xi32>`；元素多时常量层写成 `dense<"0x..">`，各元素的小端字节）里的整数
pub(crate) fn case_values(a: &Option<Attribute<'_>>) -> Option<Vec<i64>> {
    let Some(a) = a else { return Some(Vec::new()) };
    // 带类型的稠密常量（十进制列表与十六进制）都由常量层读，同它写出时的约定。只读不宽于 64 位的元素：`ints` 把每个元素
    // 截成 i64，i128 的 case 会被截错（probe switch128 回归）；宽的照旧（十进制超出 i64 时读不出，留给 `case_values_wide`）
    let narrow = matches!(a, Attribute::Builtin { ty: Some(t), .. } if t.element_type().int_width().is_some_and(|(w, _)| w <= 64));
    if narrow && let Ok(c) = mlircontext::Const::try_from(a) {
        return c.ints();
    }
    let body = match a {
        Attribute::Builtin { body, .. } => &**body,
        Attribute::DenseArray { .. } => return a.dense_ints()?.into_iter().map(|x| x.as_i64()).collect(),
        _ => return None,
    };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(parse_int)
        .collect()
}

/// `i128` 的 `case_values`（`dense<[...]>` 里的十进制，超出 64 位）
pub(crate) fn case_values_wide(a: &Option<Attribute<'_>>) -> Option<Vec<i128>> {
    let Some(Attribute::Builtin { body, .. }) = a else { return a.is_none().then(Vec::new) };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(|s| s.parse::<i128>().ok())
        .collect()
}

/// 沿 `insertvalue` 链找出结构体值 `v` 的各字段（链的起点是 undef / poison）；找不全为 `None`
pub(super) fn struct_fields(rw: &Rewriter<'_, '_>, mut v: ValueId, n: usize) -> Option<Vec<ValueId>> {
    let mut fields: Vec<Option<ValueId>> = alloc::vec![None; n];
    loop {
        if let Some(ins) = rw.ssa().value(v).defining::<llvm::InsertValueOp>() {
            let pos = ins.position.ints()?;
            let [i] = pos[..] else { return None };
            let slot = fields.get_mut(usize::try_from(i).ok()?)?;
            if slot.is_none() {
                *slot = Some(ins.value);
            }
            v = ins.container;
        } else if rw.ssa().value(v).defining::<llvm::UndefOp>().is_some() || rw.ssa().value(v).defining::<llvm::PoisonOp>().is_some() {
            return fields.into_iter().collect();
        } else {
            return None;
        }
    }
}

/// 沿 `insertvalue` 链找出聚合值 `v` 里下标路径 `path` 处的叶子：`Some(None)` 为没填过（链的起点是 undef /
/// poison）；聚合不是这样拼出来的为 `None`
pub(super) fn leaf_value(ssa: &SsaCfg<'_>, mut v: ValueId, mut path: &[i64]) -> Option<Option<ValueId>> {
    loop {
        if path.is_empty() {
            return Some(Some(v));
        }
        if let Some(ins) = ssa.value(v).defining::<llvm::InsertValueOp>() {
            let pos = ins.position.ints()?;
            if path.starts_with(&pos) {
                v = ins.value;
                path = &path[pos.len()..];
            } else {
                v = ins.container;
            }
        } else if ssa.value(v).defining::<llvm::UndefOp>().is_some() || ssa.value(v).defining::<llvm::PoisonOp>().is_some() {
            return Some(None);
        } else {
            return None;
        }
    }
}

/// 函数头：有函数体的 `llvm.func` → `func.func`（签名取入口块参数），声明删掉
pub(super) fn header(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, op: OpId) {
    let Some(f) = ssa.op(op).get::<llvm::LLVMFuncOp>() else { return };
    let Some(&entry) = ssa.region(f.body).blocks().first() else {
        ssa.op_mut(op).erase();
        return;
    };
    let inputs: Vec<Type<'static>> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone().into_static()).collect();
    let sym_name = match &f.sym_name {
        Attribute::Str { lit, .. } => String::from(&**lit),
        _ => return,
    };
    // 模块内部的（`internal` / `private` 链接）记成 private
    let local = matches!(&f.linkage, Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("internal") || b.contains("private")));
    let mut b = super::Build::new(ssa, cx.dialects());
    let n = b.op(
        &func::FuncOp {
            sym_name,
            function_type: Type::Function(Box::new(FunctionType { inputs, results: Vec::new() })),
            sym_visibility: local.then(|| String::from("private")),
            ..Default::default()
        },
        At::Before(op),
    );
    let r = b.ssa.op(n).region(0);
    b.ssa.region_mut(f.body).splice(r, 0);
    b.ssa.op_mut(op).erase();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        let s = Ty::parse("!llvm.struct<(i8, i32, ptr, i16)>").unwrap();
        assert_eq!((s.size(), s.align()), (24, 8));
        assert_eq!((s.field_offset(1), s.field_offset(2), s.field_offset(3)), (Some(4), Some(8), Some(16)));
        let p = Ty::parse("!llvm.struct<packed (i8, i32)>").unwrap();
        assert_eq!((p.size(), p.field_offset(1)), (5, Some(1)));
        let a = Ty::parse("!llvm.array<3 x !llvm.struct<(i32, f64)>>").unwrap();
        assert_eq!((a.size(), a.align()), (48, 8));
        assert_eq!(Ty::parse("i1").unwrap().size(), 1);
        assert_eq!(Ty::parse("i24").unwrap().size(), 4);
        assert_eq!(Ty::parse("array<4 x ptr>").unwrap().size(), 32);
        assert!(Ty::parse("vector<4xf32>").is_none());
    }
}

/// 变参函数类型（`!llvm.func<i32 (ptr, ...)>` 的尖括号里）的固定参数个数
pub(super) fn var_fixed(body: &str) -> Option<usize> {
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?;
    let open = inner.find('(')?;
    let params = inner[open + 1..].strip_suffix(')')?;
    // 顶层逗号分隔（类型里可能有尖括号、圆括号）
    let mut depth = 0i32;
    let mut n = 0usize;
    let mut cur = String::new();
    let mut fixed = None;
    for ch in params.chars().chain(core::iter::once(',')) {
        match ch {
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                if cur.trim() == "..." {
                    fixed = Some(n);
                } else if !cur.trim().is_empty() {
                    n += 1;
                }
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    fixed
}

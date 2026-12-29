//! 从 llvm 方言选指令（`llvm_to_riscv`、`llvm_to_aarch64`）共用的部分，不是 pass：
//!
//! - llvm 类型在 64 位目标（LP64，RV64 与 AArch64 相同）上的布局（自然对齐，同 `e-m:e-p:64:64-i64:64-i128:128-n32:64-S128`）：
//!   大小、对齐、结构体字段偏移，供 `getelementptr` 算偏移。llvm 的数组 / 结构体类型在 [`TypeData::Extended`] 里存的是原文
//!   （`<4 x i32>`、`<(i32, ptr)>`），这里自己读。
//! - 整数常量的读法与按位宽规范化、`switch` 的分支值、沿 `insertvalue` 链取结构体字段。
//! - 函数头：有函数体的 `llvm.func` 换成 `func.func`（返回值走寄存器，签名只有参数），声明删掉。

use mlirformat::{Shaped, Const};
use alloc::boxed::Box;
use alloc::vec::Vec;

use alloc::string::String;

use mlircontext::{Attr, AttrData, BlockId, TypeData, OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::{func, llvm};
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::RegionDom;
use crate::layout::LlvmTy;
use crate::PassCx;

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
    pub(super) fn of(ctx: &Context, attrs: Option<Attr>, i: usize) -> Self {
        if has_attr(ctx, attrs, i, "llvm.zeroext") {
            Self::Zero
        } else if has_attr(ctx, attrs, i, "llvm.signext") {
            Self::Sign
        } else {
            Self::None
        }
    }

    /// 前 `n` 个参数的
    pub(super) fn all(ctx: &Context, attrs: Option<Attr>, n: usize) -> Vec<Self> {
        (0..n).map(|i| Self::of(ctx, attrs, i)).collect()
    }

    /// `llvm.return`（`op`）所在函数的返回值的
    pub(super) fn of_return(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Self {
        let ctx = ssa.ctx();
        let f = ssa.op(op).parent_op().and_then(|f| ssa.op(f).get::<llvm::LLVMFuncOp>());
        Self::of(ctx, f.and_then(|f| f.res_attrs), 0)
    }
}

/// 参数属性 `attrs` 里第 `i` 个带属性 `name`
pub(super) fn has_attr(ctx: &Context, attrs: Option<Attr>, i: usize, name: &str) -> bool {
    let Some(AttrData::Array(dicts)) = attrs.map(|x| ctx.attr_data(x)) else { return false };
    matches!(dicts.get(i).map(|x| ctx.attr_data(*x)), Some(AttrData::Dict(d)) if d.iter().any(|a| a.0 == ctx.sym(name)))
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
pub(super) fn prepare(ssa: &mut StaticSingleAssignment<'_>, region: RegionId) {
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
fn sink_cmps(ssa: &mut StaticSingleAssignment<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let cmps: Vec<OpId> = blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| ssa.op(o).is::<llvm::ICmpOp>()).collect();
    for c in cmps {
        let Some(home) = ssa.op(c).parent_block() else { continue };
        let res = ssa.op(c).results()[0];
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
            let mut map = mlircontext::Mapping::new();
            let n = ssa.op_mut(c).clone_op(&mut map);
            ssa.op_mut(n).insert(At::Before(first));
            let nv = ssa.op(n).results()[0];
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
pub(super) fn layout_blocks(ssa: &mut StaticSingleAssignment<'_>, region: RegionId) {
    let blocks = ssa.region(region).blocks().to_vec();
    let n = blocks.len();
    if n < 3 {
        return;
    }
    let g = RegionDom::new(ssa, region);
    let (index, succs, dom) = (|b: BlockId| g.index(b), &g.succs, &g.tree);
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
    // 循环只在块不太多的函数里看（超过 2000 块的照原来次序接）
    let preds = g.preds();
    // 以 `b` 为头的循环里的块（受 `b` 支配的块跳回 `b`，从它们逆着边走到 `b` 为止）记成 `inside[x] == b`；不是循环头为 `false`
    let mut inside = alloc::vec![usize::MAX; n];
    let mark_loop = |b: usize, inside: &mut [usize]| -> bool {
        let mut stack: Vec<usize> = preds[b].iter().copied().filter(|&p| dom.dominates(b, p)).collect();
        let found = !stack.is_empty();
        inside[b] = b;
        while let Some(x) = stack.pop() {
            if core::mem::replace(&mut inside[x], b) != b {
                stack.extend_from_slice(&preds[x]);
            }
        }
        found
    };
    let mut placed = alloc::vec![false; n];
    let mut order = Vec::with_capacity(n);
    // 链断了另起的次序：先热块、再冷块、最后正常去向；排过的不会再空出来，各自只往后走
    let mut next = [0usize; 3];
    let mut cur = Some(0usize);
    while let Some(b) = cur {
        placed[b] = true;
        order.push(b);
        let cands: Vec<usize> = succs[b].iter().copied().filter(|&s| !placed[s] && !cold[s]).collect();
        let looping = if n <= 2000 && cands.len() > 1 && mark_loop(b, &mut inside) { cands.iter().copied().find(|&s| inside[s] == b) } else { None };
        cur = normal[b]
            .filter(|&s| !placed[s])
            .or(looping)
            .or_else(|| cands.first().copied())
            .or_else(|| {
                (0..3).find_map(|k| {
                    while next[k] < n && (placed[next[k]] || (k < 2 && follows[next[k]]) || (k < 1 && cold[next[k]])) {
                        next[k] += 1;
                    }
                    (next[k] < n).then_some(next[k])
                })
            });
    }
    ssa.region_mut(region).reorder(order.iter().map(|&k| blocks[k]).collect());
}

/// `case_values`（`dense<[1, 2]> : vector<2xi32>`；元素多时常量层写成 `dense<"0x..">`，各元素的小端字节）里的整数
pub(crate) fn case_values(ctx: &Context, a: &Option<Attr>) -> Option<Vec<i64>> {
    let Some(a) = a else { return Some(Vec::new()) };
    // 带类型的稠密常量（十进制列表与十六进制）都由常量层读，同它写出时的约定。只读不宽于 64 位的元素：`ints` 把每个元素
    // 截成 i64，i128 的 case 会被截错（probe switch128 回归）；宽的照旧（十进制超出 i64 时读不出，留给 `case_values_wide`）
    let narrow = matches!(ctx.attr_data(*a), AttrData::Builtin { ty: Some(t), .. } if Shaped::int_width_of(ctx.elem(*t), ctx).is_some_and(|(w, _)| w <= 64));
    if narrow && let Some(c) = mlirformat::Const::of(ctx, *a) {
        return c.ints(ctx);
    }
    let body = match ctx.attr_data(*a) {
        AttrData::Builtin { body, .. } => &*body,
        AttrData::DenseArray { .. } => return a.dense_ints()?.into_iter().map(|x| x.as_i64()).collect(),
        _ => return None,
    };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(parse_int)
        .collect()
}

/// `i128` 的 `case_values`（`dense<[...]>` 里的十进制，超出 64 位）
pub(crate) fn case_values_wide(ctx: &Context, a: &Option<Attr>) -> Option<Vec<i128>> {
    let Some(AttrData::Builtin { body, .. }) = a.map(|x| ctx.attr_data(x)) else { return a.is_none().then(Vec::new) };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(|s| s.parse::<i128>().ok())
        .collect()
}

/// 聚合的一个叶子：（`insertvalue` / `extractvalue` 的位置，类型，字节偏移）
pub(super) type Leaf = (Vec<i64>, LlvmTy, u64);

/// 类型 `t` 的各叶子（标量），嵌套的结构体、数组一直拆到底；标量自己是一个叶子（位置为空）
pub(super) fn leaves(t: &LlvmTy) -> Vec<Leaf> {
    fn walk(t: &LlvmTy, path: &mut Vec<i64>, off: u64, out: &mut Vec<Leaf>) {
        match t {
            LlvmTy::Array(n, e) => {
                for i in 0..*n {
                    path.push(i as i64);
                    walk(e, path, off + i * e.size(), out);
                    path.pop();
                }
            }
            LlvmTy::Struct { fields, .. } => {
                for (i, f) in fields.iter().enumerate() {
                    let fo = t.field_offset(i).unwrap_or(0);
                    path.push(i as i64);
                    walk(f, path, off + fo, out);
                    path.pop();
                }
            }
            t => out.push((path.clone(), t.clone(), off)),
        }
    }
    let mut out = Vec::new();
    walk(t, &mut Vec::new(), 0, &mut out);
    out
}

/// 沿 `insertvalue` 链找出聚合值 `v` 里下标路径 `path` 处的叶子：`Some(None)` 为没填过（链的起点是 undef /
/// poison）；聚合不是这样拼出来的为 `None`
pub(super) fn leaf_value(ssa: &StaticSingleAssignment<'_>, mut v: ValueId, mut path: &[i64]) -> Option<Option<ValueId>> {
    let ctx = ssa.ctx();
    loop {
        if path.is_empty() {
            return Some(Some(v));
        }
        if let Some(ins) = ssa.value(v).defining::<llvm::InsertValueOp>() {
            let pos = Const::ints_of(ctx, ins.position)?;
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
pub(super) fn header(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    let ctx = cx.ctx();
    let Some(f) = ssa.op(op).get::<llvm::LLVMFuncOp>() else { return };
    let Some(&entry) = ssa.region(f.body).blocks().first() else {
        ssa.op_mut(op).erase();
        return;
    };
    let inputs: Vec<Ty> = ssa.block(entry).args().iter().map(|&a| ssa.value(a).ty().clone()).collect();
    let sym_name = match ctx.attr_data(f.sym_name) {
        AttrData::Str { text: lit, .. } => String::from(ctx.sym_str(*lit)),
        _ => return,
    };
    // 模块内部的（`internal` / `private` 链接）记成 private
    let local = matches!(&f.linkage, Some(AttrData::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("internal") || b.contains("private")));
    let mut b = super::Build::new(ssa, cx.dialects());
    let n = b.op(
        &func::FuncOp {
            sym_name,
            function_type: ctx.ty(TypeData::Function { inputs: inputs.into(), results: Vec::new().into() }),
            sym_visibility: local.then(|| String::from("private")),
            ..Default::default()
        },
        At::Before(op),
    );
    let r = b.ssa.op(n).regions()[0];
    b.ssa.region_mut(f.body).splice(r, 0);
    b.ssa.op_mut(op).erase();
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

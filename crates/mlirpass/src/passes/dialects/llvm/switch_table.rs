//! `SwitchToTable`（`llvm-switch-to-table`，同 LLVM SimplifyCFG 的 `SwitchToLookupTable`）：`llvm.switch` 的各个去向都只是
//! 给合流块传常量时，换成按下标读常量数组，连分支一起去掉。
//!
//! - 去向：合流块本身，或只有一条 `llvm.br ^合流(常量..)`、前驱都是这个 switch 的块；全部去向（含 default）汇到同一个合流块；
//! - case 至少 3 个，case 值的跨度 ≤ 256 且 ≤ case 数的两倍（够稠密）；default 是只有 `llvm.unreachable` 的块时没有缺省值；
//! - 每个合流参数一张表（`private constant` 全局量，跨度内没有 case 的位置填缺省值）；各去向传的同一个常量不建表；
//! - 常量除整数、浮点外也认地址（`llvm.mlir.addressof`，不含线程局部量）与空指针：这一列的表是指针数组，初值写在 initializer
//!   区域里（rustc 的 `match n { 0 => "X0", 1 => "X1", .. }`：一列串的地址、一列长度）；`undef` / `poison` 的格子随便填；
//!   有缺省值时下标越界先钳到 0 再读（不越界读），读出的值再按越界选缺省值；
//! - 同 LLVM 按 known bits 判下标必在表内：switch 值无符号的上界 M 已知（`and` 常量、`zext`、`urem` / `lshr` 常量）、case 都非负、
//!   0..=M 够稠密时，表从 0 排到 M（没有 case 的位置填缺省值），不做越界检查（rustc 的 `match b & 7 { 0.. 6, _ }`）；
//!   case 的跨度正好占满 switch 值的位宽时（u8 的 3..=255）同样不做越界检查。
//! - 整体不够稠密、但由几段够稠密的值拼成的（DWARF 常量：标准段 0x01..、厂商段 0x2001.. / 0x3fe1..）：各段拆成各自的
//!   switch 再换（[`split_runs`]），前面逐段判 `x - 段下界 < 段跨度`；不成段的 case 留在最后的 switch 里。
//!
//! 要在模块里加全局量，在模块层跑（各函数依次处理）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, BlockId, TypeData, OpId, Sym, Ty, ValueId};
use mlirformat::{ApInt, Scalar};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::LlvmType as _;
use mlirformat::dialects::{builtin, llvm};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::{case_values, Build};

use crate::{BranchTable, Pass, PassCx, PassError};

/// case 值跨度的上限
const MAX_RANGE: i64 = 256;

/// 稀疏的 switch 里一段至少这么多个 case 才拆出来（拆一段要一次范围判断加一次查表，约十来条指令；留成比较每个 case 六条上下）
const MIN_RUN: usize = 4;

/// switch 换成查表
#[derive(Default)]
pub struct SwitchToTable;

impl SwitchToTable {
    pub fn new() -> Self {
        Self
    }
}

/// 常量的字面量（整数或浮点；`dense<[..]>` 里的写法）
fn literal(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<String> {
    let c = ssa.value(v).defining::<llvm::ConstantOp>()?;
    let ty = &c.res;
    match &c.value {
        a @ AttrData::Int { .. } => Some(Scalar::Int(a.int_at(ssa.cfg().interners().legacy_type(*ty))?).print(ssa.cfg().interners().legacy_type(*ty))),
        a @ AttrData::Float { .. } => Some(Scalar::Float(a.float_at(ssa.cfg().interners().legacy_type(*ty))?).print(ssa.cfg().interners().legacy_type(*ty))),
        AttrData::Bool(b) => Some(String::from(if *b { "1" } else { "0" })),
        _ => None,
    }
}

/// 表里的一格
#[derive(Clone, PartialEq)]
enum Cell {
    /// 整数或浮点的字面量
    Lit(String),
    /// 全局量或函数的地址（`llvm.mlir.addressof` 的符号）
    Addr(Attr),
    /// 空指针
    Null,
    /// `undef` / `poison`：填什么都行
    Any,
}

/// 值 `v` 能放进表里时是哪种格子；`tls` 是模块里线程局部量的名字（它们的地址不是常量）
fn cell(ssa: &StaticSingleAssignment<'_>, v: ValueId, tls: &[String]) -> Option<Cell> {
    let d = ssa.value(v);
    if d.defining::<llvm::UndefOp>().is_some() || d.defining::<llvm::PoisonOp>().is_some() {
        return Some(Cell::Any);
    }
    match d.ty().llvm_ptr_space() {
        None => return literal(ssa, v).map(Cell::Lit),
        Some(0) => {}
        // 表的元素是 0 号地址空间的指针，别的地址空间类型对不上
        Some(_) => return None,
    }
    if d.defining::<llvm::ZeroOp>().is_some() {
        return Some(Cell::Null);
    }
    let a = d.defining::<llvm::AddressOfOp>()?;
    let AttrData::SymbolRef(path) = &a.global_name else { return None };
    let name = path.last()?;
    let name = name.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(name);
    (!tls.iter().any(|t| t == name)).then(|| Cell::Addr(IntoStatic::into_static(a.global_name.clone())))
}

/// 去向 `t`（switch 的第 `k` 个后继）：最终的合流块与传给它的值
fn resolve(ssa: &StaticSingleAssignment<'_>, branches: &BranchTable, sw: OpId, k: usize, t: BlockId) -> Option<(BlockId, Vec<ValueId>)> {
    let blk = ssa.block(t);
    let only = blk.first_op().filter(|&o| Some(o) == blk.last_op());
    if let Some(br) = only.and_then(|o| ssa.op(o).get::<llvm::BrOp>())
        && blk.args().is_empty()
        && blk.preds().iter().all(|u| u.op == sw)
    {
        return Some((br.dest, br.dest_operands));
    }
    Some((t, branches.operands(ssa, sw, k)?))
}

/// 整体不够稠密的 switch（各去向都只给同一个合流块传常量）里够稠密的各段（跨度 ≤ case 数的两倍、case 不少于 [`MIN_RUN`]）
/// 拆成各自的 switch，返回这些新 switch（调用者接着把它们换成查表）：
///
/// ```text
/// switch x, ^d [..]   →   cond_br (x - lo1 <u span1), ^t1, ^n1
///                         ^t1: switch x, ^d [第 1 段的 case]
///                         ^n1: cond_br (x - lo2 <u span2), ^t2, ^n2
///                         ..
///                         ^nk: switch x, ^d [不成段的 case]        （没有剩下的就是 br ^d）
/// ```
///
/// gimli 的 `DwAt::static_string`（281 路，值分布在 0x01..0x8c、0x2001..、0x2101..、0x3fe1.. 等 11 段里）原来整个留成比较树
fn split_runs<'a>(ssa: &mut StaticSingleAssignment<'_>, cx: PassCx<'_>, branches: &BranchTable, sw: OpId, s: &llvm::SwitchOp, vals: &[i64], tls: &[String]) -> Vec<OpId> {
    let xty = IntoStatic::into_static(ssa.value(s.value).ty().clone());
    let (Some(segments), Some(from)) = (s.case_operand_segments.ints(), ssa.op(sw).parent_block()) else { return Vec::new() };
    let Some(region) = ssa.block(from).parent() else { return Vec::new() };
    if !matches!(xty, TypeData::Integer { width, .. } if width <= 64) || segments.len() != vals.len() {
        return Vec::new();
    }
    // 各去向（含 default，除非它是 unreachable）都只给同一个合流块传常量
    let succs = ssa.op(sw).successors().to_vec();
    let mut merge: Option<BlockId> = None;
    for (k, &t) in succs.iter().enumerate() {
        if k == 0 && unreachable_block(ssa, t) {
            continue;
        }
        match resolve(ssa, branches, sw, k, t) {
            Some((m, ops)) if merge.is_none_or(|x| x == m) && ops.iter().all(|&v| cell(ssa, v, tls).is_some()) => merge = Some(m),
            _ => return Vec::new(),
        }
    }
    // 按值排好，从小到大贪心地取段
    let mut order: Vec<usize> = (0..vals.len()).collect();
    order.sort_by_key(|&i| vals[i]);
    let span = |i: usize, j: usize| vals[order[j]].checked_sub(vals[order[i]]).and_then(|d| d.checked_add(1));
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < order.len() {
        let mut j = i;
        while j + 1 < order.len() && span(i, j + 1).is_some_and(|n| n <= MAX_RANGE && n <= 2 * (j + 2 - i) as i64) {
            j += 1;
        }
        if j + 1 - i >= MIN_RUN {
            runs.push((i, j));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    if runs.is_empty() {
        return Vec::new();
    }
    // 各 case 的实参
    let mut ops: Vec<&[ValueId]> = Vec::with_capacity(vals.len());
    let mut rest = &s.case_operands[..];
    for &n in &segments {
        let (head, tail) = rest.split_at(n as usize);
        ops.push(head);
        rest = tail;
    }
    // 只含 `picked`（`order` 的下标）这些 case 的 switch
    let part = |picked: &[usize]| {
        let ids: Vec<usize> = picked.iter().map(|&k| order[k]).collect();
        let values: Vec<String> = ids.iter().map(|&c| alloc::string::ToString::to_string(&vals[c])).collect();
        let body = if values.len() == 1 { format!("<{}>", values[0]) } else { format!("<[{}]>", values.join(", ")) };
        llvm::SwitchOp {
            value: s.value,
            default_operands: s.default_operands.clone(),
            case_operands: ids.iter().flat_map(|&c| ops[c].iter().copied()).collect(),
            case_values: Some(AttrData::Builtin { name: Str::from("dense"), body: Str::from(body), ty: Some(Type::vector(&[ids.len() as i64], &[], xty.clone())) }),
            case_operand_segments: Attribute::dense_array(32, &ids.iter().map(|&c| ops[c].len() as i32).collect::<Vec<_>>()),
            default_destination: s.default_destination,
            case_destinations: ids.iter().map(|&c| s.case_destinations[c]).collect(),
            ..Default::default()
        }
    };
    let mut taken = alloc::vec![false; order.len()];
    let mut made = Vec::new();
    let mut at = At::Before(sw);
    let i1 = mlirformat::Cursor::fixed_type("i1");
    for &(i, j) in &runs {
        taken[i..=j].iter_mut().for_each(|t| *t = true);
        let (table, next) = (ssa.region_mut(region).add_block(), ssa.region_mut(region).add_block());
        let mut b = Build::new(ssa, cx.dialects());
        let h_x = b.ssa.cfg().interners().legacy_ty(&xty);
        let int = |b: &mut Build<'_, '_>, v: i64| b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, xty.clone()), res: h_x, ..Default::default() }, at);
        let lo = int(&mut b, vals[order[i]]);
        let idx = b.value(&llvm::SubOp { lhs: s.value, rhs: lo, res: h_x, ..Default::default() }, at);
        let n = int(&mut b, span(i, j).expect("取段时算过"));
        let h_i1 = b.ssa.cfg().interners().legacy_ty(&i1);
        let inside = b.value(&llvm::ICmpOp { predicate: llvm::ICmpPredicate::Ult, lhs: idx, rhs: n, res: h_i1, ..Default::default() }, at);
        b.op(&llvm::CondBrOp { condition: inside, true_dest: table, false_dest: next, ..Default::default() }, at);
        made.push(b.op(&part(&(i..=j).collect::<Vec<_>>()), At::End(table)));
        at = At::End(next);
    }
    let left: Vec<usize> = (0..order.len()).filter(|&k| !taken[k]).collect();
    let mut b = Build::new(ssa, cx.dialects());
    if left.is_empty() {
        b.op(&llvm::BrOp { dest: s.default_destination, dest_operands: s.default_operands.clone(), ..Default::default() }, at);
    } else {
        b.op(&part(&left), at);
    }
    ssa.op_mut(sw).erase();
    made
}

/// 整数值 `v` 无符号的上界（看不出时取位宽的全 1）
fn umax(ssa: &StaticSingleAssignment<'_>, v: ValueId, depth: u32) -> Option<u64> {
    let w = ssa.value(v).ty().scalar_int_width()?;
    let all = ApInt::low_bits(u64::MAX, w);
    if let Some(c) = ssa.const_u64(v) {
        return Some(c);
    }
    if depth == 0 {
        return Some(all);
    }
    let sub = |x: ValueId| umax(ssa, x, depth - 1).unwrap_or(all);
    let m = if let Some(a) = ssa.value(v).defining::<llvm::AndOp>() {
        sub(a.lhs).min(sub(a.rhs))
    } else if let Some(z) = ssa.value(v).defining::<llvm::ZExtOp>() {
        sub(z.arg)
    } else if let Some(r) = ssa.value(v).defining::<llvm::URemOp>() {
        match ssa.const_u64(r.rhs) {
            Some(c) if c > 0 => sub(r.lhs).min(c - 1),
            _ => all,
        }
    } else if let Some(r) = ssa.value(v).defining::<llvm::LShrOp>() {
        match ssa.const_u64(r.rhs) {
            Some(k) if k < u64::from(w) => sub(r.lhs) >> k,
            _ => all,
        }
    } else {
        all
    };
    Some(m.min(all))
}

/// 只有 `llvm.unreachable` 的块
fn unreachable_block(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> bool {
    let blk = ssa.block(b);
    blk.first_op().is_some_and(|o| Some(o) == blk.last_op() && ssa.op(o).is::<llvm::UnreachableOp>())
}

impl Pass for SwitchToTable {
    fn name(&self) -> &str {
        "llvm-switch-to-table"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        if !ssa.op(op).is::<builtin::ModuleOp>() {
            return Ok(());
        }
        let branches = BranchTable::upstream();
        let funcs: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
        let (mut taken, mut tls): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        // 本模块里定义的局部（private / internal）全局量：地址之差链接时就能算定，指向它们的指针表可以存相对偏移
        let mut local: Vec<String> = Vec::new();
        for o in ssa.op(op).preorder().collect::<Vec<_>>() {
            let Some(g) = ssa.op(o).get::<llvm::GlobalOp>() else { continue };
            if g.thread_local_ {
                tls.push(g.sym_name.clone());
            } else if matches!(&g.linkage, AttrData::Extended { ext, .. } if matches!(ext.body.as_deref(), Some("<private>" | "<internal>")))
                && (g.value.is_some() || !ssa.region(g.initializer).blocks().is_empty())
            {
                local.push(g.sym_name.clone());
            }
            taken.push(g.sym_name);
        }
        for f in funcs {
            let fname = match ssa.op(f).get::<llvm::LLVMFuncOp>().map(|x| x.sym_name) {
                Some(AttrData::Str { lit, .. }) => String::from(&*lit),
                _ => continue,
            };
            let mut switches: Vec<OpId> = ssa.op(f).preorder().filter(|&o| ssa.op(o).is::<llvm::SwitchOp>()).collect();
            // 稀疏的 switch 拆出的各段接在后面，同样换成查表
            let mut next = 0;
            // 拆出来的各段：进到它之前已经判过值在段内，查表时不用再判
            let mut checked: Vec<OpId> = Vec::new();
            while let Some(&sw) = switches.get(next) {
                next += 1;
                let Some(s) = ssa.op(sw).get::<llvm::SwitchOp>() else { continue };
                let Some(vals) = case_values(&s.case_values) else { continue };
                if vals.len() < 3 || vals.len() != s.case_destinations.len() {
                    continue;
                }
                let (mut lo, hi) = (*vals.iter().min().expect("非空"), *vals.iter().max().expect("非空"));
                let Some(mut range) = hi.checked_sub(lo).and_then(|r| r.checked_add(1)) else { continue };
                // 下标必在表内：表排满 0..=M（缺省值也算一个去向，算稠密时多算一个）
                let has_default = !unreachable_block(ssa, s.default_destination);
                let covered = has_default
                    && lo >= 0
                    && umax(ssa, s.value, 6).is_some_and(|m| {
                        let m = m as i64;
                        m >= hi && m < MAX_RANGE && m + 1 <= 2 * (vals.len() as i64 + 1)
                    });
                if covered {
                    lo = 0;
                    range = umax(ssa, s.value, 6).expect("上面算过") as i64 + 1;
                }
                if range > MAX_RANGE || range > 2 * vals.len() as i64 + i64::from(covered) * 2 {
                    let made = split_runs(ssa, cx, &branches, sw, &s, &vals, &tls);
                    checked.extend(&made);
                    switches.extend(made);
                    continue;
                }
                // 各去向：后继 0 是 default，之后依次是各 case
                let succs = ssa.op(sw).successors().to_vec();
                if succs.first() != Some(&s.default_destination) {
                    continue;
                }
                let mut merge: Option<BlockId> = None;
                let mut rows: Vec<Vec<ValueId>> = Vec::new();
                let mut ok = true;
                for (k, &t) in succs.iter().enumerate() {
                    if k == 0 && !has_default {
                        rows.push(Vec::new());
                        continue;
                    }
                    match resolve(ssa, &branches, sw, k, t) {
                        Some((m, ops)) if merge.is_none_or(|x| x == m) && ops.iter().all(|&v| cell(ssa, v, &tls).is_some()) => {
                            merge = Some(m);
                            rows.push(ops);
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                let Some(m) = merge.filter(|_| ok) else { continue };
                let tys: Vec<Ty> = ssa.block(m).args().iter().map(|&a| IntoStatic::into_static(ssa.value(a).ty().clone())).collect();
                if tys.is_empty() || rows.iter().any(|r| !r.is_empty() && r.len() != tys.len()) {
                    continue;
                }
                // 每个参数：（各 case 的字面量，缺省的字面量）
                let x = s.value;
                // 跨度要在 switch 值的位宽里写得下（越界比较的常量）
                let TypeData::Integer { width, .. } = *ssa.value(x).ty() else { continue };
                // 跨度正好是整个位宽（u8 的 3..=255 按有符号看是 -128..=127）：减去下界后每个值都落在表内，不用越界检查
                let full = width < 63 && range == 1i64 << width;
                if !covered && !full && width < 63 && range >= 1i64 << width {
                    continue;
                }
                let at = At::Before(sw);
                let mut b = Build::new(ssa, cx.dialects());
                let xty = b.ty(x);
                let int = |b: &mut Build<'_, '_>, v: i64, t: Ty| b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, t.clone()), res: b.ssa.cfg().interners().legacy_ty(t), ..Default::default() }, at);
                let idx = if lo == 0 {
                    x
                } else {
                    let c = int(&mut b, lo, &xty);
                    b.value(&llvm::SubOp { lhs: x, rhs: c, res: b.ssa.cfg().interners().legacy_ty(&xty), ..Default::default() }, at)
                };
                let (inb, safe) = if has_default && !covered && !full && !checked.contains(&sw) {
                    let n = int(&mut b, range, &xty);
                    let i1 = mlirformat::Cursor::fixed_type("i1");
                    let h_res = b.ssa.cfg().interners().legacy_ty(&i1);
                    let inb = b.value(&llvm::ICmpOp { predicate: llvm::ICmpPredicate::Ult, lhs: idx, rhs: n, res: h_res, ..Default::default() }, at);
                    let z = int(&mut b, 0, &xty);
                    (Some(inb), b.value(&llvm::SelectOp { condition: inb, true_value: idx, false_value: z, res: b.ssa.cfg().interners().legacy_ty(&xty), ..Default::default() }, at))
                } else {
                    (None, idx)
                };
                // 下标零扩展到 i64（gep 的下标按有符号扩展，窄的下标会被当成负数）
                let i64t = Ty::I64;
                let h_res = b.ssa.cfg().interners().legacy_ty(&i64t);
                let safe = if width < 64 { b.value(&llvm::ZExtOp { arg: safe, res: h_res, ..Default::default() }, at) } else { safe };
                let mut outs = Vec::new();
                for (j, ty) in tys.iter().enumerate() {
                    // 各去向在这一列的格子：`cells[0]` 是缺省的（没有缺省值时算“随便”）
                    let cells: Vec<Cell> = rows.iter().map(|r| r.get(j).map_or(Cell::Any, |&v| cell(b.ssa, v, &tls).expect("上面查过是常量"))).collect();
                    // “随便”的格子填成这一列头一个定下来的值；整列都随便时原样传
                    let Some(first) = cells.iter().position(|c| *c != Cell::Any) else {
                        outs.push(rows[1][j]);
                        continue;
                    };
                    let fill = |c: &Cell| if *c == Cell::Any { cells[first].clone() } else { c.clone() };
                    let def = (has_default && cells[0] != Cell::Any).then(|| rows[0][j]);
                    let hole = fill(&cells[usize::from(!has_default)]);
                    let mut table: Vec<Cell> = (0..range).map(|_| hole.clone()).collect();
                    for (i, &v) in vals.iter().enumerate() {
                        table[(v - lo) as usize] = fill(&cells[i + 1]);
                    }
                    // 各去向都是同一个常量：不建表
                    if table.iter().all(|t| *t == table[0]) && (!has_default || hole == table[0]) {
                        outs.push(rows[first][j]);
                        continue;
                    }
                    let mut name = format!("__switch_table.{fname}");
                    let mut k = 0;
                    while taken.contains(&name) {
                        k += 1;
                        name = format!("__switch_table.{fname}.{k}");
                    }
                    taken.push(name.clone());
                    let ptr = mlirformat::Cursor::fixed_type("!llvm.ptr");
                    let lits: Option<Vec<String>> = table.iter().map(|c| if let Cell::Lit(s) = c { Some(s.clone()) } else { None }).collect();
                    // 表的元素压成装得下所有值的最窄整数（同 LLVM SwitchLookupTable 收窄元素类型）：取数 ldrb / ldrh、下标不用 ×8，
                    // 读出后零 / 符号扩展回原类型；指针表不收窄
                    let (mut ety, ext) = lits.as_deref().map_or((ptr.clone(), None), |l| narrow_table(ty, l));
                    // 指针表的各格都指向本模块的局部全局量（或是空指针）时存 32 位的「目标 − 表头」（同 LLVM 的相对查找表）：
                    // 每格 4 字节，位置无关链接下没有逐格的动态重定位（绝对地址表每格另占一条 24 字节的 RELATIVE，gimli 一千多条）。
                    // 空指针的格子存 0（没有目标会正好在表头），读出来是 0 时给空指针
                    let has_null = table.contains(&Cell::Null);
                    let rel = lits.is_none()
                        && table.iter().all(|c| match c {
                            Cell::Addr(AttrData::SymbolRef(path)) => path.last().is_some_and(|n| {
                                let n = n.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(n);
                                local.iter().any(|l| l == n)
                            }),
                            Cell::Null => true,
                            _ => false,
                        });
                    if rel {
                        ety = Ty::I32;
                    }
                    let gty = mlirformat::Cursor::fixed_type(&format!("!llvm.array<{range} x {ety}>"));
                    let value = lits.map(|l| AttrData::Builtin { name: Str::from("dense"), body: Str::from(format!("<[{}]>", l.join(", "))), ty: Some(mlirformat::Cursor::fixed_type(&format!("tensor<{range}x{ety}>"))) });
                    let by_region = value.is_none();
                    // 按元素大小对齐（不写的话目标文件里按 1 字节对齐，不足一条缓存行的小表会落在奇地址）；指针与其余类型按 8
                    let align = match ety {
                        TypeData::Integer { width, .. } => i64::from(width.div_ceil(8).next_power_of_two().min(16)),
                        _ => 8,
                    };
                    let global = b.op(
                        &llvm::GlobalOp {
                            global_type: gty.clone(),
                            constant: true,
                            sym_name: name.clone(),
                            linkage: AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<private>")), params: Vec::new() }), ty: None },
                            value,
                            alignment: Some(Attribute::of_int(align.into(), Ty::I64)),
                            ..Default::default()
                        },
                        At::Before(f),
                    );
                    // 指针表：初值在 initializer 区域里从全 0 起逐格插入，空指针的格子就是 0
                    if by_region {
                        let r = b.ssa.op(global).region(0);
                        let end = At::End(b.ssa.region_mut(r).add_block());
                        let h_gty = b.ssa.cfg().interners().legacy_ty(&gty);
                        let h_ptr = b.ssa.cfg().interners().legacy_ty(&ptr);
                        let mut acc = b.value(&llvm::ZeroOp { res: h_gty, ..Default::default() }, end);
                        let (i64t, i32t) = (Ty::I64, Ty::I32);
                        let (h_i64, h_i32) = (b.ssa.cfg().interners().legacy_ty(&i64t), b.ssa.cfg().interners().legacy_ty(&i32t));
                        for (i, c) in table.iter().enumerate() {
                            let Cell::Addr(sym) = c else { continue };
                            let mut a = b.value(&llvm::AddressOfOp { global_name: sym.clone(), res: h_ptr, ..Default::default() }, end);
                            if rel {
                                let me = b.value(&llvm::AddressOfOp { global_name: AttrData::SymbolRef(alloc::vec![Str::from(name.clone())]), res: h_ptr, ..Default::default() }, end);
                                let x = b.value(&llvm::PtrToIntOp { arg: a, res: h_i64, ..Default::default() }, end);
                                let y = b.value(&llvm::PtrToIntOp { arg: me, res: h_i64, ..Default::default() }, end);
                                let d = b.value(&llvm::SubOp { lhs: x, rhs: y, res: h_i64, ..Default::default() }, end);
                                a = b.value(&llvm::TruncOp { arg: d, res: h_i32, ..Default::default() }, end);
                            }
                            acc = b.value(&llvm::InsertValueOp { container: acc, value: a, position: Attribute::dense_array(64, &[i as i64]), res: h_gty, ..Default::default() }, end);
                        }
                        b.op(&llvm::ReturnOp { arg: alloc::vec![acc], ..Default::default() }, end);
                    }
                    let ptr = mlirformat::Cursor::fixed_type("!llvm.ptr");
                    let h_res = b.ssa.cfg().interners().legacy_ty(&ptr);
                    let g = b.value(&llvm::AddressOfOp { global_name: AttrData::SymbolRef(alloc::vec![Str::from(name)]), res: h_res, ..Default::default() }, at);
                    let h_res = b.ssa.cfg().interners().legacy_ty(&ptr);
                    let p = b.value(
                        &llvm::GEPOp {
                            base: g,
                            dynamic_indices: alloc::vec![safe],
                            raw_constant_indices: Attribute::dense_array(32, &[i32::MIN]),
                            elem_type: AttrData::Type(ety.clone()),
                            res: h_res,
                            ..Default::default()
                        },
                        at,
                    );
                    let h_res = b.ssa.cfg().interners().legacy_ty(&ety);
                    let v = b.value(&llvm::LoadOp { addr: p, res: h_res, ..Default::default() }, at);
                    // 相对偏移：符号扩展后加回表头
                    let v = if rel {
                        let i64t = Ty::I64;
                        let off = b.value(&llvm::SExtOp { arg: v, res: b.ssa.cfg().interners().legacy_ty(&i64t), ..Default::default() }, at);
                        let h_ptr = b.ssa.cfg().interners().legacy_ty(&ptr);
                        let p = b.value(
                            &llvm::GEPOp {
                                base: g,
                                dynamic_indices: alloc::vec![off],
                                raw_constant_indices: Attribute::dense_array(32, &[i32::MIN]),
                                elem_type: AttrData::Type(Ty::I8),
                                res: h_ptr,
                                ..Default::default()
                            },
                            at,
                        );
                        if has_null {
                            let i1 = Ty::I1;
                            let zero = b.value(&llvm::ZeroOp { res: b.ssa.cfg().interners().legacy_ty(&ety), ..Default::default() }, at);
                            let null = b.value(&llvm::ZeroOp { res: h_ptr, ..Default::default() }, at);
                            let none = b.value(&llvm::ICmpOp { predicate: llvm::ICmpPredicate::Eq, lhs: v, rhs: zero, res: b.ssa.cfg().interners().legacy_ty(&i1), ..Default::default() }, at);
                            b.value(&llvm::SelectOp { condition: none, true_value: null, false_value: p, res: h_ptr, ..Default::default() }, at)
                        } else {
                            p
                        }
                    } else {
                        v
                    };
                    let v = match ext {
                        Some(false) => b.value(&llvm::ZExtOp { arg: v, res: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at),
                        Some(true) => b.value(&llvm::SExtOp { arg: v, res: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at),
                        None => v,
                    };
                    outs.push(match (inb, def) {
                        (Some(c), Some(d)) => b.value(&llvm::SelectOp { condition: c, true_value: v, false_value: d, res: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at),
                        _ => v,
                    });
                }
                b.op(&llvm::BrOp { dest: m, dest_operands: outs, ..Default::default() }, at);
                ssa.op_mut(sw).erase();
            }
        }
        Ok(())
    }
}

/// 表元素的类型：整数 `ty` 的各值都装得下 8 / 16 / 32 位（比 `ty` 窄）时取最窄的——无符号装得下用零扩展（`Some(false)`），
/// 只有有符号装得下用符号扩展（`Some(true)`）；不收窄为 `(ty, None)`
fn narrow_table(ty: Ty, table: &[String]) -> (Ty, Option<bool>) {
    let TypeData::Integer { width, .. } = *ty else { return (ty.clone(), None) };
    let vals: Option<Vec<i128>> = table.iter().map(|t| t.trim().parse::<i128>().ok()).collect();
    let Some(vals) = vals else { return (ty.clone(), None) };
    for n in [8u32, 16, 32] {
        if n >= width {
            break;
        }
        let umax = (1i128 << n) - 1;
        if vals.iter().all(|&v| (0..=umax).contains(&v)) {
            return (Type::int(n), Some(false));
        }
        let (smin, smax) = (-(1i128 << (n - 1)), (1i128 << (n - 1)) - 1);
        if vals.iter().all(|&v| (smin..=smax).contains(&v)) {
            return (Type::int(n), Some(true));
        }
    }
    (ty.clone(), None)
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(SwitchToTable::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// `match b & 7 { 0..=6 => .., _ => 37 }`：下标的上界 7 已知，表排满 0..=7（7 填缺省值），不做越界检查
    #[test]
    fn known_range_no_check() {
        let src = r#"module {
  llvm.func @f(%b: i8) -> i64 {
    %c7 = llvm.mlir.constant(7 : i8) : i8
    %x = llvm.and %b, %c7 : i8
    llvm.switch %x : i8, ^d [
      0: ^m(%k3 : i64),
      1: ^m(%k7 : i64),
      2: ^m(%k11 : i64),
      3: ^m(%k19 : i64),
      4: ^m(%k23 : i64),
      5: ^m(%k29 : i64),
      6: ^m(%k31 : i64)
    ]
  ^d:
    llvm.br ^m(%k37 : i64)
  ^m(%r: i64):
    llvm.return %r : i64
  }
}
"#;
        // 常量定义在入口块前面（switch 的去向参数要支配）
        let src = src.replace(
            "    %c7 = llvm.mlir.constant(7 : i8) : i8\n",
            "    %c7 = llvm.mlir.constant(7 : i8) : i8\n    %k3 = llvm.mlir.constant(3 : i64) : i64\n    %k7 = llvm.mlir.constant(7 : i64) : i64\n    %k11 = llvm.mlir.constant(11 : i64) : i64\n    %k19 = llvm.mlir.constant(19 : i64) : i64\n    %k23 = llvm.mlir.constant(23 : i64) : i64\n    %k29 = llvm.mlir.constant(29 : i64) : i64\n    %k31 = llvm.mlir.constant(31 : i64) : i64\n    %k37 = llvm.mlir.constant(37 : i64) : i64\n",
        );
        let got = run(&src);
        assert!(!got.contains("llvm.switch"), "{got}");
        assert!(got.contains("[3, 7, 11, 19, 23, 29, 31, 37]"), "{got}");
        // 值都装得下 u8：表压成 i8，读出后零扩展
        assert!(got.contains("!llvm.array<8 x i8>") && got.contains("llvm.zext"), "{got}");
        assert!(!got.contains("llvm.icmp") && !got.contains("llvm.select"), "{got}");
    }

    /// `match n { 0 => Some("X0"), .., _ => None }`：一列串的地址（缺省是空指针）、一列长度（缺省是 poison）
    #[test]
    fn pointer_column() {
        let src = r#"module {
  llvm.mlir.global internal constant @a(dense<[88, 48]> : tensor<2xi8>) : !llvm.array<2 x i8>
  llvm.mlir.global internal constant @b(dense<[88, 49]> : tensor<2xi8>) : !llvm.array<2 x i8>
  llvm.mlir.global internal constant @c(dense<[88, 49, 48]> : tensor<3xi8>) : !llvm.array<3 x i8>
  llvm.func @f(%x: i16) -> !llvm.ptr {
    %pa = llvm.mlir.addressof @a : !llvm.ptr
    %pb = llvm.mlir.addressof @b : !llvm.ptr
    %pc = llvm.mlir.addressof @c : !llvm.ptr
    %k2 = llvm.mlir.constant(2 : i64) : i64
    %k3 = llvm.mlir.constant(3 : i64) : i64
    %any = llvm.mlir.poison : i64
    %null = llvm.mlir.zero : !llvm.ptr
    llvm.switch %x : i16, ^m(%null, %any : !llvm.ptr, i64) [
      0: ^m(%pa, %k2 : !llvm.ptr, i64),
      1: ^m(%pb, %k2 : !llvm.ptr, i64),
      2: ^m(%pc, %k3 : !llvm.ptr, i64),
      4: ^m(%pa, %k2 : !llvm.ptr, i64)
    ]
  ^m(%p: !llvm.ptr, %n: i64):
    %q = llvm.getelementptr %p[%n] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    llvm.return %q : !llvm.ptr
  }
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch"), "{got}");
        // 指针表：各格都指向本模块的局部量，存相对表头的 32 位偏移；5 格，3 号（没有 case）是空指针，不插入（留 0）
        assert!(got.contains("@__switch_table.f()") && got.contains(": !llvm.array<5 x i32> {"), "{got}");
        assert!(got.contains("alignment = 4 : i64"), "相对偏移表按 4 对齐：{got}");
        assert_eq!(got.matches("llvm.insertvalue").count(), 4, "{got}");
        assert_eq!(got.matches("llvm.trunc").count(), 4, "每格是「目标 − 表头」截成 i32：{got}");
        assert!(got.contains("llvm.mlir.zero : !llvm.array<5 x i32>") && !got.contains("llvm.mlir.undef"), "没填的格子要是 0：{got}");
        // 读出的偏移加回表头；偏移是 0 的给空指针
        assert!(got.contains("llvm.icmp \"eq\""), "{got}");
        // 长度表：缺省是 poison，空位随便填，读出后不用再选
        assert!(got.contains("[2, 2, 3, 2, 2]"), "{got}");
        assert_eq!(got.matches("llvm.select").count(), 3, "下标钳位一次、偏移为 0 选空一次、越界选空一次：{got}");
    }

    /// 线程局部量的地址不是常量：不换
    #[test]
    fn thread_local_address_kept() {
        let src = r#"module {
  llvm.mlir.global internal thread_local @t(0 : i32) : i32
  llvm.mlir.global internal @g(0 : i32) : i32
  llvm.func @f(%x: i8) -> !llvm.ptr {
    %pt = llvm.mlir.addressof @t : !llvm.ptr
    %pg = llvm.mlir.addressof @g : !llvm.ptr
    %null = llvm.mlir.zero : !llvm.ptr
    llvm.switch %x : i8, ^m(%null : !llvm.ptr) [
      0: ^m(%pg : !llvm.ptr),
      1: ^m(%pt : !llvm.ptr),
      2: ^m(%pg : !llvm.ptr)
    ]
  ^m(%p: !llvm.ptr):
    llvm.return %p : !llvm.ptr
  }
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.switch") && !got.contains("__switch_table"), "{got}");
    }

    /// u8 的 case 占满 0..=255 的大半（按有符号看跨度正好 256）：减去下界后必在表内，不做越界检查，没有 case 的位置填缺省值
    #[test]
    fn full_width_no_check() {
        let cases: String = (3..=255u32).filter(|v| v % 5 != 0).map(|v| format!("      {}: ^m(%k{} : i32),\n", v as u8 as i8, v % 7)).collect();
        let consts: String = (0..7).map(|k| format!("    %k{k} = llvm.mlir.constant({} : i32) : i32\n", k + 10)).collect();
        let src = format!("module {{\n  llvm.func @f(%x: i8) -> i32 {{\n{consts}    %d = llvm.mlir.constant(99 : i32) : i32\n    llvm.switch %x : i8, ^m(%d : i32) [\n{}\n    ]\n  ^m(%r: i32):\n    llvm.return %r : i32\n  }}\n}}\n", cases.trim_end_matches(",\n"));
        let got = run(&src);
        assert!(!got.contains("llvm.switch") && got.contains("!llvm.array<256 x i8>"), "{got}");
        assert!(!got.contains("llvm.icmp") && !got.contains("llvm.select"), "{got}");
        // 表从 -128 起：-128（= 128，128 % 7 = 2）在第 0 格，0（没有 case）在第 128 格
        assert!(got.contains("<[12, 13, 99,"), "{got}");
    }

    /// 跨度差一格没占满位宽（i8 的 -128..=126，跨度 255）：127 不在表内，越界检查要留着
    #[test]
    fn almost_full_width_checked() {
        let cases: String = (-128..=126i32).filter(|v| v % 5 != 0 || *v == -128 || *v == 126).map(|v| format!("      {v}: ^m(%k{} : i32),\n", v.rem_euclid(7))).collect();
        let consts: String = (0..7).map(|k| format!("    %k{k} = llvm.mlir.constant({} : i32) : i32\n", k + 10)).collect();
        let src = format!("module {{\n  llvm.func @f(%x: i8) -> i32 {{\n{consts}    %d = llvm.mlir.constant(99 : i32) : i32\n    llvm.switch %x : i8, ^m(%d : i32) [\n{}\n    ]\n  ^m(%r: i32):\n    llvm.return %r : i32\n  }}\n}}\n", cases.trim_end_matches(",\n"));
        let got = run(&src);
        assert!(!got.contains("llvm.switch") && got.contains("!llvm.array<255 x i8>"), "{got}");
        assert!(got.contains("llvm.icmp \"ult\"") && got.matches("llvm.select").count() == 2, "下标钳位一次、越界选缺省一次：{got}");
    }

    /// 1 号地址空间的指针：表的元素类型对不上，不换
    #[test]
    fn other_address_space_kept() {
        let src = r#"module {
  llvm.mlir.global internal @g(0 : i32) {addr_space = 1 : i32} : i32
  llvm.mlir.global internal @h(0 : i32) {addr_space = 1 : i32} : i32
  llvm.func @f(%x: i8) -> !llvm.ptr<1> {
    %pg = llvm.mlir.addressof @g : !llvm.ptr<1>
    %ph = llvm.mlir.addressof @h : !llvm.ptr<1>
    %null = llvm.mlir.zero : !llvm.ptr<1>
    llvm.switch %x : i8, ^m(%null : !llvm.ptr<1>) [
      0: ^m(%pg : !llvm.ptr<1>),
      1: ^m(%ph : !llvm.ptr<1>),
      2: ^m(%pg : !llvm.ptr<1>)
    ]
  ^m(%p: !llvm.ptr<1>):
    llvm.return %p : !llvm.ptr<1>
  }
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.switch") && !got.contains("__switch_table"), "{got}");
    }

    /// 两段稠密的值（1..=5、0x2001..=0x2004）加一个孤零零的 900：两段各成一张表，900 留在最后的 switch 里
    #[test]
    fn sparse_runs_split() {
        let values = [1, 2, 3, 4, 5, 0x2001, 0x2002, 0x2003, 0x2004, 900];
        let consts: String = (0..values.len()).map(|k| format!("    %k{k} = llvm.mlir.constant({} : i64) : i64\n", 100 + k)).collect();
        let cases: String = values.iter().enumerate().map(|(k, v)| format!("      {v}: ^m(%k{k} : i64)")).collect::<Vec<_>>().join(",\n");
        let src = format!("module {{\n  llvm.func @f(%x: i16) -> i64 {{\n{consts}    %d = llvm.mlir.constant(7 : i64) : i64\n    llvm.switch %x : i16, ^m(%d : i64) [\n{cases}\n    ]\n  ^m(%r: i64):\n    llvm.return %r : i64\n  }}\n}}\n");
        let got = run(&src);
        assert!(got.contains("[100, 101, 102, 103, 104]") && got.contains("[105, 106, 107, 108]"), "{got}");
        assert_eq!(got.matches("llvm.cond_br").count(), 2, "{got}");
        // 段内判断只在进各段之前做一次，查表时不再判（也就没有兜底越界的 select）
        assert_eq!(got.matches("\"ult\"").count(), 2, "{got}");
        assert!(!got.contains("llvm.select"), "{got}");
        // 剩下的 switch 只有 900 一路
        assert_eq!(got.matches("llvm.switch").count(), 1, "{got}");
        assert!(got.contains("900: ^") && !got.contains("8193: ^"), "{got}");
    }

    /// 稀疏、也凑不出一段（每段不到 4 个 case）：不动
    #[test]
    fn sparse_without_runs_kept() {
        let values = [1, 2, 3, 500, 501, 502, 9000];
        let cases: String = values.iter().map(|v| format!("      {v}: ^m(%k : i64)")).collect::<Vec<_>>().join(",\n");
        let src = format!("module {{\n  llvm.func @f(%x: i16) -> i64 {{\n    %k = llvm.mlir.constant(1 : i64) : i64\n    %d = llvm.mlir.constant(7 : i64) : i64\n    llvm.switch %x : i16, ^m(%d : i64) [\n{cases}\n    ]\n  ^m(%r: i64):\n    llvm.return %r : i64\n  }}\n}}\n");
        let got = run(&src);
        assert!(!got.contains("llvm.cond_br") && !got.contains("__switch_table") && got.matches("llvm.switch").count() == 1, "{got}");
    }

    /// 表按元素大小对齐：收窄成 i8 的按 1，i16 的按 2，指针按 8（不写时目标文件里一律按 1）
    #[test]
    fn table_alignment() {
        let one = |ty: &str, vals: [i64; 4]| {
            let consts: String = vals.iter().enumerate().map(|(k, v)| format!("    %k{k} = llvm.mlir.constant({v} : {ty}) : {ty}\n")).collect();
            let cases: String = (0..4).map(|k| format!("      {k}: ^m(%k{k} : {ty})")).collect::<Vec<_>>().join(",\n");
            run(&format!("module {{\n  llvm.func @f(%x: i8) -> {ty} {{\n{consts}    %d = llvm.mlir.constant(0 : {ty}) : {ty}\n    llvm.switch %x : i8, ^m(%d : {ty}) [\n{cases}\n    ]\n  ^m(%r: {ty}):\n    llvm.return %r : {ty}\n  }}\n}}\n"))
        };
        let got = one("i64", [10, 20, 30, 40]);
        assert!(got.contains("!llvm.array<4 x i8>") && got.contains("alignment = 1 : i64"), "{got}");
        let got = one("i64", [1000, 2000, 3000, 4000]);
        assert!(got.contains("!llvm.array<4 x i16>") && got.contains("alignment = 2 : i64"), "{got}");
        let got = one("i64", [1 << 40, 2 << 40, 3 << 40, 4 << 40]);
        assert!(got.contains("!llvm.array<4 x i64>") && got.contains("alignment = 8 : i64"), "{got}");
    }

    /// 指向别的模块的全局量（这里只有声明）：地址之差链接时不一定算得出，表里还是存绝对地址
    #[test]
    fn external_pointer_column_absolute() {
        let src = r#"module {
  llvm.mlir.global external constant @a() : !llvm.array<2 x i8>
  llvm.mlir.global external constant @b() : !llvm.array<2 x i8>
  llvm.func @f(%x: i8) -> !llvm.ptr {
    %pa = llvm.mlir.addressof @a : !llvm.ptr
    %pb = llvm.mlir.addressof @b : !llvm.ptr
    llvm.switch %x : i8, ^m(%pa : !llvm.ptr) [
      0: ^m(%pa : !llvm.ptr),
      1: ^m(%pb : !llvm.ptr),
      2: ^m(%pa : !llvm.ptr),
      3: ^m(%pb : !llvm.ptr)
    ]
  ^m(%p: !llvm.ptr):
    llvm.return %p : !llvm.ptr
  }
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch") && got.contains(": !llvm.array<4 x !llvm.ptr> {") && got.contains("alignment = 8 : i64"), "{got}");
        assert!(!got.contains("llvm.trunc") && !got.contains("llvm.ptrtoint"), "{got}");
    }

    /// 相对偏移表里没有空指针：读出后直接加回表头，不用判 0
    #[test]
    fn relative_pointer_column_without_null() {
        let src = r#"module {
  llvm.mlir.global private constant @a(dense<[88, 48]> : tensor<2xi8>) : !llvm.array<2 x i8>
  llvm.mlir.global internal constant @b(dense<[88, 49]> : tensor<2xi8>) : !llvm.array<2 x i8>
  llvm.func @f(%x: i8) -> !llvm.ptr {
    %pa = llvm.mlir.addressof @a : !llvm.ptr
    %pb = llvm.mlir.addressof @b : !llvm.ptr
    llvm.switch %x : i8, ^m(%pa : !llvm.ptr) [
      0: ^m(%pa : !llvm.ptr),
      1: ^m(%pb : !llvm.ptr),
      2: ^m(%pa : !llvm.ptr),
      3: ^m(%pb : !llvm.ptr)
    ]
  ^m(%p: !llvm.ptr):
    llvm.return %p : !llvm.ptr
  }
}
"#;
        let got = run(src);
        assert!(!got.contains("llvm.switch") && got.contains(": !llvm.array<4 x i32> {"), "{got}");
        assert!(got.contains("llvm.sext") && !got.contains("llvm.icmp \"eq\""), "{got}");
    }
}

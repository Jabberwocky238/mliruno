//! PTX 内联汇编的生成（上游 `PtxBuilder`，`BasicPtxBuilderInterface.cpp`）：按读写方式收集值、推出寄存器约束，
//! 改写占位符，生成 `llvm.inline_asm`，再把结果接回原 op。

use mlirformat::Shaped;
use crate::consts::CtxBuild;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Context, TypeTrait};
use mlircontext::At;
use mlirformat::dialects::llvm::{self, LlvmStruct, LlvmPtr};

use crate::passes::conversions::Build;

/// 值在 PTX 里的读写方式（上游 `PTXRegisterMod`）
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mod {
    Read,
    Write,
    ReadWrite,
}

/// 字面、不 packed 的 `!llvm.struct<(a, b)>` 的各成员类型
pub(super) fn struct_body(ctx: &Context, t: Ty) -> Option<Vec<Ty>> {
    LlvmStruct::of(t, ctx).filter(|s| s.name.is_none() && !s.packed)?.fields
}

/// 标量类型的寄存器约束字母
fn scalar_reg(ctx: &Context, t: Ty) -> Option<char> {
    use mlircontext::Signedness::Signless;
    Some(match ctx.ty_data(t) {
        TypeData::Integer { signedness: Signless, width: 1 } => 'b',
        TypeData::Integer { signedness: Signless, width: 16 } => 'h',
        TypeData::Integer { signedness: Signless, width: 32 } => 'r',
        TypeData::Integer { signedness: Signless, width: 64 } => 'l',
        &TypeData::Float(mlircontext::FloatKind::F32) => 'f',
        &TypeData::Float(mlircontext::FloatKind::F64) => 'd',
        _ if LlvmPtr::of(t, ctx).map(|p| p.space) == Some(3) => 'r',
        _ if LlvmPtr::of(t, ctx).map(|p| p.space).is_some() => 'l',
        _ => return None,
    })
}

/// 类型的寄存器约束（同上游 `getRegisterType(Type)`：小向量按打包后的宽度）
fn reg_of_type(ctx: &Context, t: Ty) -> Option<char> {
    let Some(shape) = Shaped::of(t, ctx).and_then(|s| s.shape) else { return scalar_reg(ctx, t) };
    let lanes: i64 = Shaped::dims_of(t, ctx).map_or(1, |d| d.iter().product());
    let _ = shape;
    let e = ctx.elem(t);
    let eb = ctx.bit_width(e).unwrap_or(0);
    let float = matches!(ctx.ty_data(e), TypeData::Float(_));
    if lanes <= 1 {
        return scalar_reg(ctx, e);
    }
    let widened = match lanes {
        2 if matches!(e, Ty::F16 | Ty::BF16) => ctx.ty(TypeData::Float(mlircontext::FloatKind::F32)),
        2 if float && eb == 8 => ctx.ty(TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 16 }),
        4 if !float && eb == 8 => ctx.ty(TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 32 }),
        4 if float && eb == 8 => ctx.ty(TypeData::Float(mlircontext::FloatKind::F32)),
        4 if float && eb == 4 => ctx.ty(TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 16 }),
        _ => e.clone(),
    };
    scalar_reg(ctx, widened)
}

/// 生成器的状态
pub(super) struct Ptx {
    /// 作 asm 操作数的值
    operands: Vec<ValueId>,
    mods: Vec<Mod>,
    constraints: String,
    has_result: bool,
}

impl Ptx {
    pub(super) fn new() -> Self {
        Self { operands: Vec::new(), mods: Vec::new(), constraints: String::new(), has_result: false }
    }

    /// 加入一个值（同上游 `PtxBuilder::insertValue`）；`ty` 为写出值的类型（写的值还不存在）
    pub(super) fn insert(&mut self, b: &mut Build<'_, '_>, v: Option<ValueId>, ty: Ty, m: Mod, at: At) -> Option<()> {
        let ctx = &b.ssa.ctx().clone();
        self.mods.push(m);
        let prefix = match m {
            Mod::Read => "",
            Mod::Write => "=",
            Mod::ReadWrite => "+",
        };
        if let Some(fields) = struct_body(ctx, ty) {
            if m == Mod::Write {
                self.has_result = true;
            }
            for (i, t) in fields.iter().enumerate() {
                if m != Mod::Write {
                    let h_res = t;
                    let x = b.value(&llvm::ExtractValueOp { container: v?, position: ctx.dense_array(64, &[i as i64]), res: *h_res, ..Default::default() }, at);
                    self.add(x, m);
                }
                if m == Mod::ReadWrite {
                    self.constraints.push_str(&format!("{i},"));
                } else {
                    self.constraints.push_str(&format!("{prefix}{},", reg_of_type(ctx, *t)?));
                }
            }
            return Some(());
        }
        let reg = match v {
            Some(v) if b.ssa.value(v).defining_op().is_some_and(|d| b.ssa.op(d).is::<llvm::ConstantOp>()) => 'n',
            _ => reg_of_type(ctx, ty)?,
        };
        match (m, v) {
            (Mod::Write, _) => self.has_result = true,
            (_, Some(v)) => self.add(v, m),
            _ => return None,
        }
        self.constraints.push_str(&format!("{prefix}{reg},"));
        Some(())
    }

    fn add(&mut self, v: ValueId, m: Mod) {
        if m == Mod::Read {
            self.operands.push(v);
            return;
        }
        if m == Mod::ReadWrite {
            self.operands.push(v);
        }
        self.has_result = true;
    }

    /// 生成并替换 `o`：`results` 为 `o` 的结果类型；`predicate` 有谓词；`side` 有副作用；`manual` 占位符由 op 自己编号
    pub(super) fn build(mut self, b: &mut Build<'_, '_>, o: OpId, ptx: &str, results: &[Ty], predicate: bool, side: bool, manual: bool) {
        let ctx = &b.ssa.ctx().clone();
        let at = At::Before(o);
        let rw_mods: Vec<usize> = (0..self.operands.len()).filter(|&i| self.mods.get(i) == Some(&Mod::ReadWrite)).collect();
        let rw_count = self.mods.iter().filter(|&&m| m == Mod::ReadWrite).count();
        let pack = !manual && results.len() + rw_count > 1;
        // 读写值在操作数里的位置（读写值都在最前，顺序与 mods 中的读写项一致）
        let rw_vals: Vec<ValueId> = self.rw_operands();
        let _ = rw_mods;
        let res_ty: Vec<Ty> = if !pack {
            if results.len() == 1 {
                alloc::vec![results[0].clone()]
            } else if let Some(&v) = rw_vals.first() {
                alloc::vec![b.ty(v)]
            } else {
                Vec::new()
            }
        } else {
            let mut packed: Vec<Ty> = rw_vals.iter().map(|&v| b.ty(v)).collect();
            packed.extend(results.iter().cloned());
            alloc::vec![ctx.ty(LlvmStruct { name: None, packed: false, opaque: false, fields: Some(packed) }.to_type(ctx))]
        };
        if self.constraints.ends_with(',') {
            self.constraints.pop();
        }
        let constraints = canonical(&self.constraints);
        let mut code = if manual { String::from(ptx) } else { placeholders(ptx) };
        if predicate {
            let toks: Vec<&str> = constraints.split(',').collect();
            let tied = toks.iter().rev().take_while(|t| t.trim().parse::<u32>().is_ok()).count();
            code = format!("@%{} {code}", toks.len() - tied - 1);
        }
        let mut mapped = String::with_capacity(code.len());
        let bytes: Vec<char> = code.chars().collect();
        for (i, &c) in bytes.iter().enumerate() {
            if c == '%' && bytes.get(i + 1).is_some_and(char::is_ascii_digit) {
                mapped.push('$');
            } else {
                mapped.push(c);
            }
        }
        let asm = llvm::InlineAsmOp {
            operands: self.operands.clone(),
            asm_string: ctx.str_attr(&mapped),
            constraints: ctx.str_attr(&constraints),
            has_side_effects: side,
            asm_dialect: Some(llvm::AsmDialect::Att),
            res: res_ty.iter().map(|t| t).copied().collect(),
            ..Default::default()
        };
        let n = b.op(&asm, at);
        if !self.has_result {
            b.ssa.op_mut(o).erase();
            return;
        }
        let outs = b.ssa.op(n).results().to_vec();
        if manual || !pack {
            if !results.is_empty() {
                b.ssa.op_mut(o).replace(&outs);
            } else {
                if let (Some(&post), Some(&v)) = (outs.first(), rw_vals.first()) {
                    replace_other_uses(b, v, post, n);
                }
                b.ssa.op_mut(o).erase();
            }
            return;
        }
        let st = b.ty(outs[0]);
        let fields = struct_body(ctx, st).unwrap_or_default();
        let unpacked: Vec<ValueId> = fields.into_iter().enumerate().map(|(i, t)| {
            let h_res = t;
            b.value(&llvm::ExtractValueOp { container: outs[0], position: ctx.dense_array(64, &[i as i64]), res: h_res, ..Default::default() }, at)
        }).collect();
        for (k, &v) in rw_vals.iter().enumerate() {
            replace_other_uses(b, v, unpacked[k], n);
        }
        if results.is_empty() {
            b.ssa.op_mut(o).erase();
        } else {
            b.ssa.op_mut(o).replace(&unpacked[rw_vals.len()..]);
        }
    }

    /// 读写方式的操作数（按加入顺序）
    fn rw_operands(&self) -> Vec<ValueId> {
        // 操作数只含读与读写的值；按 mods 里非写项的次序对应
        let mut out = Vec::new();
        let mut k = 0;
        for &m in &self.mods {
            match m {
                Mod::Write => {}
                Mod::Read => k += 1,
                Mod::ReadWrite => {
                    if let Some(&v) = self.operands.get(k) {
                        out.push(v);
                    }
                    k += 1;
                }
            }
        }
        out
    }
}

/// `v` 除 `asm` 与原 op 以外的使用改用 `new`
fn replace_other_uses(b: &mut Build<'_, '_>, v: ValueId, new: ValueId, asm: OpId) {
    let uses: Vec<_> = b.ssa.value(v).uses().to_vec();
    for u in uses {
        if u.op == asm {
            continue;
        }
        b.ssa.op_mut(u.op).set_operand(u.index as usize, new);
    }
}

/// 约束规整（同上游 `canonicalizeRegisterConstraints`）：`+x` 改成 `=x`，并在末尾补上绑定的下标
fn canonical(csv: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut plus = Vec::new();
    for (i, t) in csv.split(',').enumerate() {
        let t = t.trim();
        if let Some(r) = t.strip_prefix('+') {
            plus.push(i);
            out.push(format!("={r}"));
        } else {
            out.push(t.to_string());
        }
    }
    out.extend(plus.into_iter().map(|i| i.to_string()));
    out.join(",")
}

/// `{$rwN}` / `{$wN}` / `{$rN}` 换成 `$k`：读写在前、写其次、读最后，各自按编号排（同上游 `rewriteAsmPlaceholders`）
fn placeholders(code: &str) -> String {
    let scan = |code: &str| -> Vec<(usize, usize, u8, u32)> {
        let mut found = Vec::new();
        let mut i = 0;
        while let Some(p) = code[i..].find("{$") {
            let s = i + p;
            let rest = &code[s + 2..];
            let (kind, skip) = if rest.starts_with("rw") {
                (0u8, 2)
            } else if rest.starts_with('w') {
                (1, 1)
            } else if rest.starts_with('r') {
                (2, 1)
            } else {
                i = s + 2;
                continue;
            };
            let digits: String = rest[skip..].chars().take_while(char::is_ascii_digit).collect();
            if digits.is_empty() || !rest[skip + digits.len()..].starts_with('}') {
                i = s + 2;
                continue;
            }
            let end = s + 2 + skip + digits.len() + 1;
            found.push((s, end, kind, digits.parse().unwrap_or(0)));
            i = end;
        }
        found
    };
    let found = scan(code);
    let mut ids: [Vec<u32>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for &(_, _, k, n) in &found {
        if !ids[k as usize].contains(&n) {
            ids[k as usize].push(n);
        }
    }
    for v in &mut ids {
        v.sort_unstable();
    }
    let base = [0, ids[0].len(), ids[0].len() + ids[1].len()];
    let mut out = String::with_capacity(code.len());
    let mut prev = 0;
    for (s, e, k, n) in found {
        out.push_str(&code[prev..s]);
        let pos = ids[k as usize].iter().position(|&x| x == n).unwrap_or(0);
        out.push_str(&format!("${}", base[k as usize] + pos));
        prev = e;
    }
    out.push_str(&code[prev..]);
    out
}

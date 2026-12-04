use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, FloatKind, ShapedKind, Type};

use crate::patterns;
use crate::{ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, nvvm};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const SHARED: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mod {
    Read,
    Write,
    ReadWrite,
}

impl Mod {
    const fn prefix(self) -> &'static str {
        match self {
            Mod::Read => "",
            Mod::Write => "=",
            Mod::ReadWrite => "+",
        }
    }
}

/// The ops lowered to inline PTX, with what of each the lowering reads
#[derive(Clone, Copy)]
enum PtxOp<'r, 'a> {
    InlinePtx(&'r Attribute<'a>),
    MbarrierInit,
    MbarrierArriveExpectTx,
    MbarrierTryWaitParity,
    BarrierArrive,
    TmaLoad,
    TmaStore,
    /// Whether the prefetch is of a tensormap
    Prefetch(bool),
    Wgmma(&'r nvvm::WgmmaMmaAsyncOp<'a>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WgmmaType {
    F16,
    Tf32,
    U8,
    S8,
    B1,
    Bf16,
    E4m3,
    E5m2,
    F32,
    S32,
}

impl WgmmaType {
    const NAMES: [(&'static str, Self); 10] = [("f16", Self::F16), ("tf32", Self::Tf32), ("u8", Self::U8), ("s8", Self::S8), ("b1", Self::B1), ("bf16", Self::Bf16), ("e4m3", Self::E4m3), ("e5m2", Self::E5m2), ("f32", Self::F32), ("s32", Self::S32)];

    fn name(self) -> &'static str {
        Self::NAMES.iter().find(|(_, v)| *v == self).map_or("", |(n, _)| n)
    }
}

fn nv_case<T: Copy>(a: Option<&Attribute<'_>>, attr: &str, names: &[(&'static str, T)]) -> Option<T> {
    let Some(Attribute::Extended { ext, .. }) = a else { return None };
    if ext.name != attr {
        return None;
    }
    let b = ext.inner()?.trim();
    names.iter().find(|(n, _)| *n == b).map(|(_, v)| *v)
}

fn shape(a: Option<&Attribute<'_>>) -> Option<[i64; 3]> {
    let Some(Attribute::Extended { ext, .. }) = a else { return None };
    let b = ext.inner()?;
    let mut out = [0i64; 3];
    for part in b.split(',') {
        let (k, v) = part.split_once('=')?;
        let i = ["m", "n", "k"].iter().position(|x| *x == k.trim())?;
        out[i] = v.trim().parse().ok()?;
    }
    Some(out)
}

#[derive(Default)]
struct Ptx {
    operands: Vec<ValueId>,
    mods: Vec<Mod>,
    constraints: String,
    has_result: bool,
}

impl Ptx {
    fn register(t: &Type<'_>) -> Option<char> {
        let scalar = |t: &Type<'_>| -> Option<char> {
            Some(match t {
                Type::Integer { width: 1, .. } => 'b',
                Type::Integer { width: 16, .. } => 'h',
                Type::Integer { width: 32, .. } => 'r',
                Type::Integer { width: 64, .. } => 'l',
                Type::Float(FloatKind::F32) => 'f',
                Type::Float(FloatKind::F64) => 'd',
                t => match LlvmType::try_from(t) {
                    Ok(LlvmType::Ptr(SHARED)) => 'r',
                    Ok(LlvmType::Ptr(_)) => 'l',
                    _ => return None,
                },
            })
        };
        if let Type::Shaped(v) = t
            && v.kind == ShapedKind::Vector
        {
            let lanes: i64 = v.dims()?.iter().product();
            let elem = &*v.elem;
            if lanes <= 1 {
                return scalar(elem);
            }
            let bits = elem.bit_width();
            let is_float = matches!(elem, Type::Float(_));
            let widened = match lanes {
                2 if matches!(elem, Type::Float(FloatKind::F16 | FloatKind::BF16)) => Type::Float(FloatKind::F32),
                2 if is_float && bits == Some(8) => Type::int(16),
                4 if matches!(elem, Type::Integer { width: 8, .. }) => Type::int(32),
                4 if is_float && bits == Some(8) => Type::Float(FloatKind::F32),
                4 if is_float && bits == Some(4) => Type::int(16),
                _ => elem.clone(),
            };
            return scalar(&widened);
        }
        scalar(t)
    }

    fn insert(&mut self, cr: &mut Cr<'_, '_, '_>, v: ValueId, m: Mod) -> Option<()> {
        self.mods.push(m);
        let ty = cr.rw.body[v].ty.clone();
        let add = |s: &mut Self, v: ValueId| {
            if m != Mod::Write {
                s.operands.push(v);
            }
            if m != Mod::Read {
                s.has_result = true;
            }
        };
        if let Ok(LlvmType::Struct { body: Some(elems), .. }) = LlvmType::try_from(&ty) {
            if m == Mod::Write {
                add(self, v);
            }
            for (i, t) in elems.iter().enumerate() {
                if m != Mod::Write {
                    let e = cr.extract(v, &[i as i64]);
                    add(self, e);
                }
                if m == Mod::ReadWrite {
                    self.constraints += &format!("{i},");
                } else {
                    self.constraints += &format!("{}{},", m.prefix(), Self::register(t)?);
                }
            }
            return Some(());
        }
        add(self, v);
        let reg = if cr.rw.body.def_of::<mlirformat::llvm::ConstantOp>(v).is_some() { 'n' } else { Self::register(&ty)? };
        self.constraints += &format!("{}{reg},", m.prefix());
        Some(())
    }

    fn canonical(csv: &str) -> String {
        let mut out = Vec::new();
        let mut plus = Vec::new();
        for (i, t) in csv.split(',').enumerate() {
            let t = t.trim();
            match t.strip_prefix('+') {
                Some(r) => {
                    plus.push(i);
                    out.push(format!("={r}"));
                }
                None => out.push(String::from(t)),
            }
        }
        out.extend(plus.into_iter().map(|i| format!("{i}")));
        out.join(",")
    }

    fn placeholders(ptx: &str) -> Vec<(Mod, u32, usize, usize)> {
        let b = ptx.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i + 2 < b.len() {
            if b[i] == b'{' && b[i + 1] == b'$' {
                let rest = &ptx[i + 2..];
                let (kind, skip) = if rest.starts_with("rw") {
                    (Mod::ReadWrite, 2)
                } else if rest.starts_with('w') {
                    (Mod::Write, 1)
                } else if rest.starts_with('r') {
                    (Mod::Read, 1)
                } else {
                    i += 1;
                    continue;
                };
                let digits: String = rest[skip..].chars().take_while(char::is_ascii_digit).collect();
                let end = i + 2 + skip + digits.len();
                if !digits.is_empty() && b.get(end) == Some(&b'}') {
                    out.push((kind, digits.parse().unwrap_or(0), i, end + 1));
                    i = end + 1;
                    continue;
                }
            }
            i += 1;
        }
        out
    }

    fn rewrite_placeholders(ptx: &str) -> String {
        let found = Self::placeholders(ptx);
        let mut ids: Vec<(Mod, u32)> = Vec::new();
        for kind in [Mod::ReadWrite, Mod::Write, Mod::Read] {
            let mut nums: Vec<u32> = found.iter().filter(|f| f.0 == kind).map(|f| f.1).collect();
            nums.sort_unstable();
            nums.dedup();
            ids.extend(nums.into_iter().map(|n| (kind, n)));
        }
        let mut out = String::new();
        let mut prev = 0;
        for (kind, n, s, e) in found {
            out += &ptx[prev..s];
            let id = ids.iter().position(|x| *x == (kind, n)).unwrap_or(0);
            out += &format!("${id}");
            prev = e;
        }
        out + &ptx[prev..]
    }

    fn pack(&self, manual: bool, n_results: usize) -> bool {
        !manual && n_results + self.mods.iter().filter(|m| **m == Mod::ReadWrite).count() > 1
    }

    fn finish<'a>(mut self, cr: &mut Cr<'_, 'a, '_>, op: OpId, ptx: String, predicate: bool, manual: bool) {
        let results = cr.rw.body[op].results.clone();
        let result_types: Vec<Type<'a>> = cr.rw.body.types(&results);
        let pack = self.pack(manual, results.len());
        let zipped: Vec<(Mod, ValueId)> = self.mods.iter().copied().zip(self.operands.iter().copied()).collect();
        let types: Vec<Type<'a>> = if !pack && results.len() == 1 {
            result_types.clone()
        } else if let (false, Some((_, v))) = (pack, zipped.iter().find(|(m, _)| *m == Mod::ReadWrite)) {
            vec![cr.rw.body[*v].ty.clone()]
        } else {
            let mut packed: Vec<Type<'a>> = zipped.iter().filter(|(m, _)| *m == Mod::ReadWrite).map(|(_, v)| cr.rw.body[*v].ty.clone()).collect();
            packed.extend(result_types.iter().cloned());
            if packed.is_empty() { Vec::new() } else { vec![LlvmType::literal(packed)] }
        };
        if self.constraints.ends_with(',') {
            self.constraints.pop();
        }
        let constraints = Self::canonical(&self.constraints);
        let mut ptx = if manual { ptx } else { Self::rewrite_placeholders(&ptx) };
        if predicate {
            let tokens: Vec<&str> = constraints.split(',').collect();
            let tied = tokens.iter().rev().take_while(|t| t.trim().parse::<u32>().is_ok()).count();
            ptx = format!("@%{} {ptx}", tokens.len() - tied - 1);
        }
        let mut mapped = String::with_capacity(ptx.len());
        let mut chars = ptx.chars().peekable();
        while let Some(c) = chars.next() {
            mapped.push(if c == '%' && chars.peek().is_some_and(char::is_ascii_digit) { '$' } else { c });
        }
        let ptx = mapped;
        let tail = Attribute::dialect("llvm.tailcallkind", "<none>");
        let operand_types = cr.rw.body.types(&self.operands);
        let asm = cr.rw.emit(llvm::InlineAsmOp { operands: self.operands.clone(), asm_string: Attribute::str(&ptx), constraints: Attribute::str(&constraints), has_side_effects: true, tail_call_kind: Some(tail), asm_dialect: Some(llvm::AsmDialect::Att), operands_ty: operand_types, res: types.clone(), ..Default::default() });
        let asm_results = cr.rw.body[asm].results.clone();
        if manual || !pack {
            if !results.is_empty() {
                cr.replace(op, asm_results.into_iter().map(|r| vec![r]).collect());
                return;
            }
            if let (Some(&post), Some(&(_, v))) = (asm_results.first(), zipped.iter().find(|(m, _)| *m == Mod::ReadWrite)) {
                cr.rw.replace_uses_if(v, post, |_, u| u.op != op && u.op != asm);
            }
            cr.erase(op);
            return;
        }
        if !self.has_result {
            cr.erase(op);
            return;
        }
        let n = match LlvmType::try_from(&types[0]) {
            Ok(LlvmType::Struct { body: Some(b), .. }) => b.len(),
            _ => 0,
        };
        let unpacked: Vec<ValueId> = (0..n).map(|i| cr.extract(asm_results[0], &[i as i64])).collect();
        let mut idx = 0;
        for (m, v) in &zipped {
            if *m != Mod::ReadWrite {
                continue;
            }
            let repl = unpacked[idx];
            idx += 1;
            cr.rw.replace_uses_if(*v, repl, |_, u| u.op != op && u.op != asm);
        }
        cr.replace(op, unpacked[idx..].iter().map(|r| vec![*r]).collect());
    }
}

pub struct NvvmToLlvm;

#[patterns]
impl NvvmToLlvm {
    fn segments(cr: &Cr<'_, '_, '_>, op: OpId) -> Vec<usize> {
        crate::llvm::targets::operand_segments(cr.rw.body, op).unwrap_or_default()
    }

    fn predicate(cr: &Cr<'_, '_, '_>, op: OpId, kind: PtxOp<'_, '_>) -> Option<ValueId> {
        let ops = &cr.rw.body[op].operands();
        let last = || ops.last().copied();
        match kind {
            PtxOp::InlinePtx(_) | PtxOp::TmaLoad | PtxOp::TmaStore => (Self::segments(cr, op).last() == Some(&1)).then(last).flatten(),
            PtxOp::MbarrierInit | PtxOp::MbarrierArriveExpectTx => (ops.len() == 3).then(last).flatten(),
            PtxOp::Prefetch(_) => (ops.len() == 2).then(last).flatten(),
            PtxOp::MbarrierTryWaitParity | PtxOp::BarrierArrive | PtxOp::Wgmma(_) => None,
        }
    }

    fn shared(cr: &Cr<'_, '_, '_>, v: ValueId) -> bool {
        matches!(LlvmType::try_from(&cr.rw.body[v].ty), Ok(LlvmType::Ptr(SHARED)))
    }

    fn ptx(cr: &Cr<'_, '_, '_>, op: OpId, kind: PtxOp<'_, '_>) -> Option<String> {
        let b = &*cr.rw.body;
        let ops = &b[op].operands();
        let space = |shared: bool, s: &'static str| if shared { s } else { "" };
        Some(match kind {
            PtxOp::InlinePtx(code) => {
                let Attribute::Str { lit, .. } = code else { return None };
                String::from_utf8_lossy(&crate::unescape(&lit)).into_owned()
            }
            PtxOp::MbarrierInit => format!("mbarrier.init{}.b64 [%0], %1;", space(Self::shared(cr, ops[0]), ".shared")),
            PtxOp::MbarrierArriveExpectTx => format!("mbarrier.arrive.expect_tx{}.b64 _, [%0], %1;", space(Self::shared(cr, ops[0]), ".shared")),
            PtxOp::MbarrierTryWaitParity => format!(
                "{{\n\t.reg .pred       P1; \n\tLAB_WAIT: \n\tmbarrier.try_wait.parity{}.b64 P1, [%0], %1, %2; \n\t@P1 bra.uni DONE; \n\tbra.uni     LAB_WAIT; \n\tDONE: \n\t}}",
                space(Self::shared(cr, ops[0]), ".shared")
            ),
            PtxOp::BarrierArrive => String::from(if ops.len() == 2 { "bar.arrive %0, %1;" } else { "bar.arrive 0, %0;" }),
            PtxOp::TmaLoad => {
                let s = Self::segments(cr, op);
                let (dim, im2col, mcast, l2) = (s[2], s[4], s[5] == 1, s[6] == 1);
                let mut ptx = format!("cp.async.bulk.tensor.{dim}d.shared::cluster.global.mbarrier::complete_tx::bytes");
                if im2col > 0 {
                    ptx += ".im2col";
                }
                if mcast {
                    ptx += ".multicast::cluster";
                }
                if l2 {
                    ptx += ".L2::cache_hint";
                }
                let regs = |from: usize, n: usize| (from..from + n).map(|r| format!("%{r}")).collect::<Vec<_>>().join(",");
                ptx += &format!(" [%0], [%1, {{{}}} ], [%{}]", regs(2, dim), 2 + dim);
                let mut r = 3 + dim;
                if im2col > 0 {
                    ptx += &format!(",{{{}}}", regs(r, im2col));
                    r += im2col;
                }
                if mcast {
                    ptx += &format!(", %{r}");
                    r += 1;
                }
                if l2 {
                    ptx += &format!(", %{r}");
                }
                ptx + ";"
            }
            PtxOp::TmaStore => {
                let dim = *Self::segments(cr, op).get(2)?;
                let coords = (2..2 + dim).map(|r| format!("%{r}")).collect::<Vec<_>>().join(", ");
                format!("cp.async.bulk.tensor.{dim}d.global.shared::cta.bulk_group [%0, {{{coords}}} ], [%1];")
            }
            PtxOp::Prefetch(_) => String::from("prefetch.tensormap [%0];"),
            PtxOp::Wgmma(w) => Self::wgmma_ptx(w)?,
        })
    }

    fn wgmma_type(a: &Attribute<'_>) -> Option<WgmmaType> {
        nv_case(Some(a), "nvvm.wgmma_type", &WgmmaType::NAMES)
    }

    fn wgmma_ptx(w: &nvvm::WgmmaMmaAsyncOp<'_>) -> Option<String> {
        let [m, n, k] = shape(Some(&w.shape))?;
        let (a, bt, d) = (Self::wgmma_type(&w.type_a)?, Self::wgmma_type(&w.type_b)?, Self::wgmma_type(&w.type_d)?);
        let f16 = matches!(a, WgmmaType::F16 | WgmmaType::Bf16);
        let regs = if d == WgmmaType::F16 { n / 4 } else { n / 2 };
        let satfinite = nv_case(w.satfinite.as_ref(), "nvvm.mma_int_overflow", &[("satfinite", true), ("wrapped", false)]).unwrap_or(false);
        let mut s = format!("{{\n.reg .pred p;\nsetp.ne.b32 p, ${}, 0;\nwgmma.mma_async.sync.aligned.m{m}n{n}k{k}.{}.{}.{}", regs * 2 + 2, d.name(), a.name(), bt.name());
        if satfinite {
            s += ".satfinite";
        }
        s += " {";
        s += &(0..regs).map(|r| format!("${r}")).collect::<Vec<_>>().join(", ");
        s += "},";
        let rc = regs * 2;
        s += &format!(" ${rc}, ${}, p", rc + 1);
        if d != WgmmaType::S32 {
            s += &format!(", ${},  ${}", rc + 3, rc + 4);
        }
        if f16 {
            s += &format!(", ${},  ${}", rc + 5, rc + 6);
        }
        s += ";\n}\n";
        Some(s)
    }

    fn const_i32(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.llvm_constant(Attribute::i32(v), Type::int(32))
    }

    fn asm_values(cr: &mut Cr<'_, '_, '_>, op: OpId, kind: PtxOp<'_, '_>) -> Option<(Vec<(ValueId, Mod)>, bool)> {
        let b = &*cr.rw.body;
        let ops = b[op].operands().clone();
        let results = b[op].results.clone();
        let mut out: Vec<(ValueId, Mod)> = Vec::new();
        match kind {
            PtxOp::MbarrierArriveExpectTx | PtxOp::TmaLoad => out.extend(ops.iter().map(|v| (*v, Mod::Read))),
            PtxOp::InlinePtx(_) => {
                let s = Self::segments(cr, op);
                let (ro, rw) = (s[0], s[1]);
                out.extend(ops[ro..ro + rw].iter().map(|v| (*v, Mod::ReadWrite)));
                out.extend(results.iter().map(|v| (*v, Mod::Write)));
                out.extend(ops[..ro].iter().map(|v| (*v, Mod::Read)));
                if s.get(2) == Some(&1) {
                    out.push((ops[ro + rw], Mod::Read));
                }
            }
            PtxOp::Wgmma(w) => {
                let (a, d) = (Self::wgmma_type(&w.type_a)?, Self::wgmma_type(&w.type_d)?);
                let (scale_d, scale_a, scale_b, layout_a, layout_b) = (Some(&w.scale_d), Some(&w.scale_a), Some(&w.scale_b), Some(&w.layout_a), Some(&w.layout_b));
                out.push((results[0], Mod::Write));
                out.push((ops[0], Mod::ReadWrite));
                out.push((ops[1], Mod::Read));
                out.push((ops[2], Mod::Read));
                let sd = nv_case(scale_d, "nvvm.wgmma_scale_out", &[("zero", 0), ("one", 1)])?;
                let c = Self::const_i32(cr, sd);
                out.push((c, Mod::Read));
                if d != WgmmaType::S32 {
                    for s in [scale_a, scale_b] {
                        let v = nv_case(s, "nvvm.wgmma_scale_in", &[("neg", -1), ("one", 1)])?;
                        let c = Self::const_i32(cr, v);
                        out.push((c, Mod::Read));
                    }
                }
                if matches!(a, WgmmaType::F16 | WgmmaType::Bf16) {
                    let la = nv_case(layout_a, "nvvm.mma_layout", &[("row", 0), ("col", 1)])?;
                    let lb = nv_case(layout_b, "nvvm.mma_layout", &[("row", 0), ("col", 1)])?;
                    let c = Self::const_i32(cr, la);
                    out.push((c, Mod::Read));
                    let c = Self::const_i32(cr, 1 - lb);
                    out.push((c, Mod::Read));
                }
                return Some((out, true));
            }
            _ => {
                out.extend(results.iter().map(|v| (*v, Mod::Write)));
                out.extend(ops.iter().map(|v| (*v, Mod::Read)));
                let ints: Vec<i64> = cr.all_attrs(op).iter().filter_map(|a| match &a.value {
                    Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
                    Some(Attribute::Bool(v)) => Some(i64::from(*v)),
                    _ => None,
                }).collect();
                for v in ints {
                    let c = Self::const_i32(cr, v);
                    out.push((c, Mod::Read));
                }
            }
        }
        Some((out, false))
    }

    #[convert(nvvm::InlinePtxOp, benefit = 2)]
    fn inline_ptx<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], ptx: nvvm::InlinePtxOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::InlinePtx(&ptx.ptx_code))
    }

    #[convert(nvvm::MBarrierInitOp, benefit = 2)]
    fn mbarrier_init<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::MBarrierInitOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::MbarrierInit)
    }

    #[convert(nvvm::MBarrierArriveExpectTxOp, benefit = 2)]
    fn mbarrier_arrive_expect_tx<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::MBarrierArriveExpectTxOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::MbarrierArriveExpectTx)
    }

    #[convert(nvvm::MBarrierTryWaitParityOp, benefit = 2)]
    fn mbarrier_try_wait_parity<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::MBarrierTryWaitParityOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::MbarrierTryWaitParity)
    }

    #[convert(nvvm::BarrierArriveOp, benefit = 2)]
    fn barrier_arrive<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::BarrierArriveOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::BarrierArrive)
    }

    #[convert(nvvm::CpAsyncBulkTensorGlobalToSharedClusterOp, benefit = 2)]
    fn tma_load<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::CpAsyncBulkTensorGlobalToSharedClusterOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::TmaLoad)
    }

    #[convert(nvvm::CpAsyncBulkTensorSharedCTAToGlobalOp, benefit = 2)]
    fn tma_store<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: nvvm::CpAsyncBulkTensorSharedCTAToGlobalOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::TmaStore)
    }

    #[convert(nvvm::PrefetchOp, benefit = 2)]
    fn prefetch<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], prefetch: nvvm::PrefetchOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::Prefetch(prefetch.tensormap))
    }

    #[convert(nvvm::WgmmaMmaAsyncOp, benefit = 2)]
    fn wgmma<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], wgmma: nvvm::WgmmaMmaAsyncOp<'a>) -> bool {
        Self::ptx_lowering(cr, op, PtxOp::Wgmma(&wgmma))
    }

    fn ptx_lowering(cr: &mut Cr<'_, '_, '_>, op: OpId, kind: PtxOp<'_, '_>) -> bool {
        let pred = Self::predicate(cr, op, kind);
        let intrinsic = match kind {
            PtxOp::MbarrierInit | PtxOp::MbarrierArriveExpectTx | PtxOp::TmaLoad | PtxOp::TmaStore => pred.is_none(),
            PtxOp::Prefetch(tensormap) => pred.is_none() || !tensormap,
            _ => false,
        };
        if intrinsic {
            return false;
        }
        let Some(ptx) = Self::ptx(cr, op, kind) else { return false };
        cr.rw.set_before(op);
        let Some((values, manual)) = Self::asm_values(cr, op, kind) else { return false };
        let mut b = Ptx::default();
        for (v, m) in values {
            if b.insert(cr, v, m).is_none() {
                return false;
            }
        }
        b.finish(cr, op, ptx, pred.is_some(), manual);
        true
    }
}

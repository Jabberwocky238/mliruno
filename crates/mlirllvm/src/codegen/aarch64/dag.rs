//! The AArch64 SelectionDAG selector of `O1` and up: a block's instructions seen as the nodes
//! `AArch64ISelLowering` leaves (`icmp` as `AArch64sub_flag` read by `AArch64csel` /
//! `AArch64brcond`), the complex patterns of `AArch64ISelDAGToDAG` (addressing modes, shifted
//! registers, add/sub immediates), the predicates and operand transforms of the patterns.

use alloc::vec::Vec;

use smallvec::SmallVec;

use super::encode::A;
use super::isel::{Class, Complex, Opcode, PATTERNS, Pred, Reg, SubReg, XForm};
use super::{Lower, Pool};
use crate::codegen::lir::{BlockId, InstId, Math, Op, Val};
use crate::codegen::machine::{Cap, DagDst, DagPattern, Kid, Lowering, Match as M, Mvt, Sd, Selector, View};
use crate::ir::{BinOp, CastOp, Error, IPred, Type};

type Dst<'t> = DagDst<'t, Opcode, Reg, SubReg, XForm>;
pub type Match = M<Reg>;

/// The AArch64 side of the selection.
pub struct AArch64;

/// The largest unsigned 12-bit immediate (`add`, scaled loads), and its shifted form's shift.
const IMM12: i64 = 1 << 12;
const IMM12_SHIFT: u32 = 12;
/// `AArch64_AM::ShiftExtendType`s of a shifted register, and where the type sits in the operand.
const LSL: i64 = 0;
const LSR: i64 = 1;
const ASR: i64 = 2;
const SHIFT_TYPE_AT: u32 = 6;

impl AArch64 {
    /// The width of the integer a load reads or a store writes (64 for any other type).
    fn memory_bits(s: &Selector<'_, '_, AArch64>, def: Option<InstId>) -> Option<u32> {
        let d = s.f.inst(def?);
        let v = match d.op {
            Op::Load { .. } => d.results[0],
            Op::Store { .. } => d.args[0],
            _ => return None,
        };
        Some(match s.f.ty(v) {
            Type::Int(width) => *width,
            _ => 64,
        })
    }

    /// `c` as an add/sub immediate (`SelectArithImmed`): 12 bits, or 12 shifted by 12; the
    /// negated forms take `-c`.
    fn arith_imm(pat: Complex, mut c: i64, names: &[u8], m: &mut Match) -> bool {
        if matches!(pat, Complex::NegAddsubShiftedImm32 | Complex::NegAddsubShiftedImm64) {
            c = c.wrapping_neg();
            if c == 0 {
                return false;
            }
        }
        let enc = if (0..IMM12).contains(&c) {
            c
        } else if c & (IMM12 - 1) == 0 && (0..IMM12).contains(&(c >> IMM12_SHIFT)) {
            (c >> IMM12_SHIFT) | IMM12
        } else {
            return false;
        };
        m.set(names[0], Cap::Imm(enc));
        true
    }
}

impl Lowering for AArch64 {
    type Opcode = Opcode;
    type Class = Class;
    type Reg = Reg;
    type Pred = Pred;
    type Complex = Complex;
    type SubReg = SubReg;
    type XForm = XForm;

    const FLAGS: Reg = Reg::NZCV;
    const COND: Sd = Sd::Imm;

    fn patterns<'t>() -> &'t [DagPattern<'t, Opcode, Class, Reg, Pred, Complex, SubReg, XForm>] {
        PATTERNS
    }

    fn is_float(c: Class) -> bool {
        c.is_float()
    }

    fn view(s: &Selector<'_, '_, AArch64>, k: Kid) -> Option<View> {
        let func = s.f;
        let kids = |ks: &[Kid]| ks.iter().copied().collect::<SmallVec<[Kid; 4]>>();
        let pred = |op: InstId| match func.op(op) {
            Op::ICmp(p) => Some(*p),
            _ => None,
        };
        let cc = |op: InstId| pred(op).map(Lower::icmp_cond);
        // A compare's type: the operands', at least 32 bits (an `i8` compares as `i32`).
        let cmp_vt = |v: Val| s.exact(v).filter(|t| matches!(t, Mvt::I32 | Mvt::I64));
        // a narrower integer, zero-extended in its register: compared as the `i32` it is there
        let narrow = |v: Val| s.mvt(v).is_some_and(|t| !t.is_float() && t.bits() < 32);
        // an `icmp`'s type and operands as the compare reads them: an equality or unsigned
        // compare of narrower integers as one of their zero-extensions
        let cmp = |op: InstId| -> Option<(Mvt, Kid, Kid)> {
            let (a, b) = (func.args(op)[0], func.args(op)[1]);
            if let Some(t) = cmp_vt(a) {
                return Some((t, Kid::V(a), Kid::V(b)));
            }
            let unsigned = !pred(op)?.is_signed();
            (narrow(a) && unsigned).then_some((Mvt::I32, Kid::Wide(a), Kid::Wide(b)))
        };
        match k {
            Kid::Root(op) => {
                let args = func.args(op);
                match *func.op(op) {
                    Op::Store { .. } if !s.is_slot(args[1]) => {
                        let x = args[0];
                        let x = if narrow(x) { Kid::Wide(x) } else { Kid::V(x) };
                        Some(View { op: Sd::St, vt: None, kids: kids(&[x, Kid::V(args[1])]) })
                    }
                    Op::CondBr { then, .. } => {
                        let i = s.single_icmp(args[0], op)?;
                        cmp(i)?;
                        Some(View { op: Sd::AArch64brcond, vt: None, kids: kids(&[Kid::Bb(then), Kid::Cond(cc(i)? as u8), Kid::Cmp(i)]) })
                    }
                    _ => None,
                }
            }
            Kid::Cmp(op) => {
                let (t, a, b) = cmp(op)?;
                Some(View { op: Sd::AArch64subFlag, vt: Some(t), kids: kids(&[a, b]) })
            }
            // a narrower integer's `i32`: a constant, or what keeps its operands' zero-extension
            Kid::Wide(v) => {
                if s.constant(v).is_some() {
                    return Some(View { op: Sd::Imm, vt: Some(Mvt::I32), kids: SmallVec::new() });
                }
                let d = func.def_of(v)?;
                let w = |i: usize| Kid::Wide(func.args(d)[i]);
                let vt = Some(Mvt::I32);
                match func.op(d) {
                    Op::Bin(BinOp::And, _) => Some(View { op: Sd::And, vt, kids: kids(&[w(0), w(1)]) }),
                    Op::Bin(BinOp::Or, _) => Some(View { op: Sd::Or, vt, kids: kids(&[w(0), w(1)]) }),
                    Op::Bin(BinOp::Xor, _) => Some(View { op: Sd::Xor, vt, kids: kids(&[w(0), w(1)]) }),
                    _ => None,
                }
            }
            Kid::Test(v) => Some(View { op: Sd::AArch64subFlag, vt: Some(cmp_vt(v)?), kids: kids(&[Kid::V(v), Kid::Const(0)]) }),
            Kid::V(v) => {
                let op = func.def_of(v)?;
                let args = func.args(op);
                let a = |i: usize| Kid::V(args[i]);
                let vt = Some(s.exact(v)?);
                let bin = |sd: Sd| Some(View { op: sd, vt, kids: kids(&[a(0), a(1)]) });
                // a shift's amount: the patterns' `i64` whatever its own type
                let shift = |sd: Sd| Some(View { op: sd, vt, kids: kids(&[a(0), Kid::Amt(args[1])]) });
                let un = |sd: Sd| Some(View { op: sd, vt, kids: kids(&[a(0)]) });
                let wide = vt.is_some_and(|t| matches!(t, Mvt::I32 | Mvt::I64 | Mvt::F32 | Mvt::F64) || t.is_vector());
                let o = func.op(op);
                match o {
                    // a lane (a constant one): a narrower integer's as the `i32` `umov` zero-extends it to
                    Op::ExtractElement if s.constant(args[1]).is_some() => {
                        let vt = if narrow(v) { Some(Mvt::I32) } else { vt };
                        return Some(View { op: Sd::VectorExtract, vt, kids: kids(&[a(0), a(1)]) });
                    }
                    Op::InsertElement if s.constant(args[2]).is_some() => {
                        let x = args[1];
                        let x = if narrow(x) { Kid::Wide(x) } else { Kid::V(x) };
                        return Some(View { op: Sd::VectorInsert, vt, kids: kids(&[a(0), x, a(2)]) });
                    }
                    // A narrower integer that stays zero-extended: the `i32` op of its zero-extensions.
                    Op::Bin(BinOp::And | BinOp::Or | BinOp::Xor, _) if narrow(v) => return Self::view(s, Kid::Wide(v)),
                    Op::ICmp(_) => {
                        let c = cc(op)?.invert();
                        cmp(op)?;
                        return Some(View { op: Sd::AArch64csel, vt: Some(Mvt::I32), kids: kids(&[Kid::Const(0), Kid::Const(1), Kid::Cond(c as u8), Kid::Cmp(op)]) });
                    }
                    Op::Select if narrow(v) => {
                        let i = s.single_icmp(args[0], op)?;
                        cmp(i)?;
                        let w = |i: usize| Kid::Wide(args[i]);
                        return Some(View { op: Sd::AArch64csel, vt: Some(Mvt::I32), kids: kids(&[w(1), w(2), Kid::Cond(cc(i)? as u8), Kid::Cmp(i)]) });
                    }
                    // Other narrower integers are the 32-bit ones they are promoted to: not these nodes.
                    _ if !wide && !matches!(o, Op::Load { .. } | Op::Cast(CastOp::Trunc)) => return None,
                    _ => {}
                }
                match o {
                    Op::Bin(b, _) => match b {
                        BinOp::Add => bin(Sd::Add),
                        BinOp::Sub => bin(Sd::Sub),
                        // a product by a power of two is a shift (`DAGCombiner::visitMUL`)
                        BinOp::Mul => match (s.constant(args[0]), s.constant(args[1])) {
                            (_, Some(c)) if c > 1 && c.count_ones() == 1 => Some(View { op: Sd::Shl, vt, kids: kids(&[a(0), Kid::Const(i64::from(c.trailing_zeros()))]) }),
                            (Some(c), _) if c > 1 && c.count_ones() == 1 => Some(View { op: Sd::Shl, vt, kids: kids(&[a(1), Kid::Const(i64::from(c.trailing_zeros()))]) }),
                            _ => bin(Sd::Mul),
                        },
                        BinOp::And => bin(Sd::And),
                        BinOp::Or => bin(Sd::Or),
                        BinOp::Xor => bin(Sd::Xor),
                        BinOp::Shl => shift(Sd::Shl),
                        BinOp::LShr => shift(Sd::Srl),
                        BinOp::AShr => shift(Sd::Sra),
                        BinOp::FAdd => bin(Sd::Fadd),
                        BinOp::FSub => bin(Sd::Fsub),
                        BinOp::FMul => bin(Sd::Fmul),
                        BinOp::FDiv => bin(Sd::Fdiv),
                        _ => None,
                    },
                    Op::Load { volatile: false, .. } if !s.is_slot(args[0]) && wide => un(Sd::Ld),
                    Op::Load { volatile: false, .. } if !s.is_slot(args[0]) && narrow(v) => Some(View { op: Sd::Ld, vt: Some(Mvt::I32), kids: kids(&[a(0)]) }),
                    Op::Select => {
                        let i = s.single_icmp(args[0], op)?;
                        cmp(i)?;
                        Some(View { op: Sd::AArch64csel, vt, kids: kids(&[a(1), a(2), Kid::Cond(cc(i)? as u8), Kid::Cmp(i)]) })
                    }
                    Op::Cast(c) => match c {
                        CastOp::ZExt => s.exact(args[0]).filter(|t| matches!(t, Mvt::I32)).and_then(|_| un(Sd::Zext)),
                        CastOp::SExt => s.exact(args[0]).filter(|t| matches!(t, Mvt::I32)).and_then(|_| un(Sd::Sext)),
                        CastOp::Trunc => (vt == Some(Mvt::I32) && s.exact(args[0]) == Some(Mvt::I64)).then(|| un(Sd::Trunc)).flatten(),
                        CastOp::SIToFP => s.exact(args[0]).filter(|t| matches!(t, Mvt::I32 | Mvt::I64)).and_then(|_| un(Sd::SintToFp)),
                        CastOp::UIToFP => s.exact(args[0]).filter(|t| matches!(t, Mvt::I32 | Mvt::I64)).and_then(|_| un(Sd::UintToFp)),
                        CastOp::FPToSI => un(Sd::FpToSint),
                        CastOp::FPToUI => un(Sd::FpToUint),
                        CastOp::FPExt => un(Sd::Fpextend),
                        CastOp::FPTrunc => un(Sd::Fpround),
                        CastOp::BitCast => un(Sd::Bitconvert),
                        _ => None,
                    },
                    Op::FNeg => un(Sd::Fneg),
                    Op::Math(Math::Sqrt) => un(Sd::Fsqrt),
                    Op::Math(Math::Fma) => Some(View { op: Sd::Fma, vt, kids: kids(&[a(0), a(1), a(2)]) }),
                    Op::Zero if vt.is_some_and(|t| !t.is_float()) => Some(View { op: Sd::Imm, vt, kids: SmallVec::new() }),
                    Op::Int(_) | Op::Float(_) => Some(View { op: if vt.is_some_and(Mvt::is_float) { Sd::Fpimm } else { Sd::Imm }, vt, kids: SmallVec::new() }),
                    _ => None,
                }
            }
            // a constant amount; an `i32` one as the `i64` zero-extension of it the register forms
            // read (its register holds it zero-extended); an `i64` one as it is
            Kid::Amt(v) if s.constant(v).is_some() => Some(View { op: Sd::Imm, vt: Some(Mvt::I64), kids: SmallVec::new() }),
            Kid::Amt(v) if s.exact(v) == Some(Mvt::I32) => Some(View { op: Sd::Zext, vt: Some(Mvt::I64), kids: kids(&[Kid::V(v)]) }),
            // a constant the view made (a shift amount of a product)
            Kid::Const(_) => Some(View { op: Sd::Imm, vt: Some(Mvt::I64), kids: SmallVec::new() }),
            Kid::Amt(_) => None,
            Kid::Cond(_) => Some(View { op: Sd::Imm, vt: Some(Mvt::I32), kids: SmallVec::new() }),
            Kid::Bb(_) => Some(View { op: Sd::Bb, vt: None, kids: SmallVec::new() }),
        }
    }

    fn imm(p: Pred, c: i64) -> bool {
        match p {
            Pred::Imm031 => (0..32).contains(&c),
            Pred::Imm063 => (0..64).contains(&c),
            // a lane of bytes, halves, words, doublewords
            Pred::VectorIndexB => (0..16).contains(&c),
            Pred::VectorIndexH => (0..8).contains(&c),
            Pred::VectorIndexS => (0..4).contains(&c),
            Pred::VectorIndexD => (0..2).contains(&c),
            Pred::VectorIndex0 => c == 0,
            Pred::Maski8OrMore => c & 0xff == 0xff,
            Pred::Maski16OrMore => c & 0xffff == 0xffff,
            Pred::LogicalImm32 => Logical::encode(c.cast_unsigned() & u64::from(u32::MAX), 32).is_some(),
            Pred::LogicalImm64 => Logical::encode(c.cast_unsigned(), 64).is_some(),
            Pred::Fpimm32 => FpImm::f32(c.cast_unsigned()).is_some(),
            Pred::Fpimm64 => FpImm::f64(c.cast_unsigned()).is_some(),
            // the transforms a pattern lists with its predicate: what the operand becomes, no test
            Pred::LogicalImm32XFORM | Pred::LogicalImm64XFORM | Pred::Fpimm32XForm | Pred::Fpimm64XForm => true,
            _ => false,
        }
    }

    fn node(p: Pred, s: &Selector<'_, '_, AArch64>, def: Option<InstId>, _root: InstId) -> bool {
        match p {
            // Loads and stores are unindexed. A load or store of an integer narrower than 32
            // bits is the zero-extending load or truncating store of the `i32` its register
            // holds it as (an `i1` as its byte); any other is plain.
            Pred::Unindexedload | Pred::Unindexedstore => true,
            Pred::Load | Pred::Store => Self::memory_bits(s, def).is_some_and(|b| b >= 32),
            Pred::Extload | Pred::Zextload | Pred::Truncstore => Self::memory_bits(s, def).is_some_and(|b| b < 32),
            Pred::Extloadi1 | Pred::Zextloadi1 => Self::memory_bits(s, def) == Some(1),
            Pred::Extloadi8 | Pred::Zextloadi8 => Self::memory_bits(s, def) == Some(8),
            Pred::Truncstorei8 => matches!(Self::memory_bits(s, def), Some(1 | 8)),
            Pred::Extloadi16 | Pred::Zextloadi16 | Pred::Truncstorei16 => Self::memory_bits(s, def) == Some(16),
            Pred::Extloadi32 | Pred::Zextloadi32 | Pred::Truncstorei32 => false,
            Pred::Sextload | Pred::Sextloadi8 | Pred::Sextloadi16 | Pred::Sextloadi32 => false,
            // the upper half known zero (`SelectionDAG::MaskedValueIsZero`, from the node alone):
            // a constant below 2^32, a zero-extension of 32 bits or fewer, a mask, a shift right
            // by 32 or more
            Pred::Top32Zero => def.is_some_and(|d| {
                let f = s.f;
                let r = f.inst(d).results[0];
                if let Some(c) = s.constant(r) {
                    return c.cast_unsigned() >> 32 == 0;
                }
                let k = |i: usize| f.args(d).get(i).and_then(|&v| s.constant(v)).map(i64::cast_unsigned);
                match f.op(d) {
                    Op::Cast(CastOp::ZExt) => s.mvt(f.args(d)[0]).is_some_and(|t| t.bits() <= 32),
                    Op::Bin(BinOp::And, _) => k(0).is_some_and(|c| c >> 32 == 0) || k(1).is_some_and(|c| c >> 32 == 0),
                    Op::Bin(BinOp::LShr, _) => k(1).is_some_and(|c| (32..64).contains(&c)),
                    _ => false,
                }
            }),
            Pred::OrDisjoint | Pred::Smullwithsignbits | Pred::Topbitsallzero32 | Pred::Topbitsallzero64 | Pred::TruncIsWorthFoldingALU => false,
            Pred::CopyFromSP | Pred::Simdimmtype10 | Pred::Anonymous14228 | Pred::Fpimm32SIMDModImmType4 => false,
            Pred::Fpimm32XForm | Pred::Fpimm64XForm | Pred::Fpimm32SIMDModImmType4XForm | Pred::LogicalImm32XFORM | Pred::LogicalImm64XFORM => false,
            p => def.and_then(|d| s.constant(s.f.inst(d).results[0])).is_some_and(|c| Self::imm(p, c)),
        }
    }

    fn complex(s: &Selector<'_, '_, AArch64>, pat: Complex, names: &[u8], k: Kid, root: InstId, m: &mut Match) -> bool {
        let v = match k {
            Kid::V(v) => v,
            // a narrower constant compared as `i32`: its zero-extension
            Kid::Wide(v) if matches!(pat, Complex::AddsubShiftedImm32 | Complex::NegAddsubShiftedImm32) => {
                let (Some(c), Some(t)) = (s.constant(v), s.mvt(v)) else { return false };
                if t.bits() >= 32 {
                    return false;
                }
                return Self::arith_imm(pat, c & ((1 << t.bits()) - 1), names, m);
            }
            Kid::Const(0) if matches!(pat, Complex::AddsubShiftedImm32 | Complex::AddsubShiftedImm64) => {
                m.set(names[0], Cap::Imm(0));
                return true;
            }
            _ => return false,
        };
        match pat {
            Complex::AmIndexed8 | Complex::AmIndexed16 | Complex::AmIndexed32 | Complex::AmIndexed64 | Complex::AmIndexed128 => {
                let size: i32 = match pat {
                    Complex::AmIndexed8 => 1,
                    Complex::AmIndexed16 => 2,
                    Complex::AmIndexed32 => 4,
                    Complex::AmIndexed64 => 8,
                    _ => 16,
                };
                let a = s.address(v, root, m);
                let ok = a.index.is_none() && a.disp % size == 0 && (0..IMM12).contains(&i64::from(a.disp / size));
                let (base, off) = match (a.base, ok) {
                    (crate::codegen::machine::Base::Val(b), true) => (b, a.disp / size),
                    _ => {
                        let g = s.f.def_of(v);
                        m.folded.retain(|&f| Some(f) != g);
                        (v, 0)
                    }
                };
                m.set(names[0], Cap::Val(base));
                m.set(names[1], Cap::Imm(off.into()));
                true
            }
            Complex::RoXindexed8 | Complex::RoXindexed16 | Complex::RoXindexed32 | Complex::RoXindexed64 | Complex::RoXindexed128 => {
                let size: u8 = match pat {
                    Complex::RoXindexed8 => 1,
                    Complex::RoXindexed16 => 2,
                    Complex::RoXindexed32 => 4,
                    Complex::RoXindexed64 => 8,
                    _ => 16,
                };
                let a = s.address(v, root, m);
                match (a.base, a.index, a.disp) {
                    (crate::codegen::machine::Base::Val(b), Some((i, scale)), 0) if scale == size || scale == 1 => {
                        let gep = s.f.def_of(v);
                        let mut scale = scale;
                        let mut i = i;
                        // a byte index that is an index times the access size (the legalizer's
                        // `getelementptr i8` of an array element): the index, shifted
                        if scale == 1 && size > 1
                            && let (Some(g), Some(k)) = (gep, s.f.def_of(i))
                            && matches!(s.f.op(k), Op::Bin(BinOp::Mul, _))
                            && s.through(k, g, root)
                        {
                            let (x, c) = (s.f.args(k)[0], s.f.args(k)[1]);
                            if s.constant(c) == Some(i64::from(size)) {
                                m.folded.push(k);
                                scale = size;
                                i = x;
                            }
                        }
                        // an index zero-extended from `i32` is its register as it is (every
                        // narrower integer lives zero-extended)
                        if let Some(z) = s.f.def_of(i)
                            && matches!(s.f.op(z), Op::Cast(CastOp::ZExt))
                            && s.exact(s.f.args(z)[0]) == Some(Mvt::I32)
                        {
                            let user = s.f.single_use(s.f.inst(z).results[0]).map(|u| u.0);
                            // only when folded: the operand is then read here, where it
                            // still lives; otherwise the zext's own result is
                            if s.foldable(z, root) || user.is_some_and(|u| s.through(z, u, root) && m.folded.contains(&u)) {
                                m.folded.push(z);
                                i = s.f.args(z)[0];
                            }
                        }
                        m.set(names[0], Cap::Val(b));
                        m.set(names[1], Cap::Val(i));
                        // `ro_Xextend`: {sign, shift}; an X index is `lsl`, shifted by the size.
                        m.set(names[2], Cap::Imm(i64::from(scale == size && size > 1)));
                        true
                    }
                    _ => false,
                }
            }
            Complex::AddsubShiftedImm32 | Complex::AddsubShiftedImm64 | Complex::NegAddsubShiftedImm32 | Complex::NegAddsubShiftedImm64 => match s.constant(v) {
                Some(c) => Self::arith_imm(pat, c, names, m),
                None => false,
            },
            Complex::ArithShiftedReg32 | Complex::ArithShiftedReg64 | Complex::LogicalShiftedReg32 | Complex::LogicalShiftedReg64 => {
                let Some(d) = s.f.def_of(v) else { return false };
                let ty = match s.f.op(d) {
                    Op::Bin(BinOp::Shl, _) => LSL,
                    Op::Bin(BinOp::LShr, _) => LSR,
                    Op::Bin(BinOp::AShr, _) => ASR,
                    _ => return false,
                };
                let bits = s.exact(v).map_or(0, |t| i64::from(t.bits()));
                let (x, amt) = (s.f.args(d)[0], s.f.args(d)[1]);
                match s.constant(amt) {
                    Some(c) if (0..bits).contains(&c) && s.foldable(d, root) => {
                        m.folded.push(d);
                        m.set(names[0], Cap::Shifted(x, ty << SHIFT_TYPE_AT | c));
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
}

/// `AArch64_AM::processLogicalImmediate`: the `N:immr:imms` of a bitmask immediate.
pub struct Logical;

impl Logical {
    fn shifted_mask(v: u64) -> bool {
        let x = (v.wrapping_sub(1)) | v;
        v != 0 && x != 0 && (x.wrapping_add(1) & x) == 0
    }

    pub fn encode(imm: u64, reg: u32) -> Option<u64> {
        let all = if reg == 64 { u64::MAX } else { (1u64 << reg) - 1 };
        if imm == 0 || imm == u64::MAX || (reg != 64 && (imm >> reg != 0 || imm == all)) {
            return None;
        }
        let mut size = reg;
        loop {
            size /= 2;
            let mask = (1u64 << size) - 1;
            if (imm & mask) != ((imm >> size) & mask) {
                size *= 2;
                break;
            }
            if size <= 2 {
                break;
            }
        }
        let mask = u64::MAX >> (64 - size);
        let mut imm = imm & mask;
        let (i, cto);
        if Self::shifted_mask(imm) {
            i = imm.trailing_zeros();
            cto = (imm >> i).trailing_ones();
        } else {
            imm |= !mask;
            if !Self::shifted_mask(!imm) {
                return None;
            }
            let clo = imm.leading_ones();
            i = 64 - clo;
            cto = clo + imm.trailing_ones() - (64 - size);
        }
        let immr = u64::from((size - i) & (size - 1));
        let mut nimms = !(u64::from(size) - 1) << 1;
        nimms |= u64::from(cto - 1);
        let n = ((nimms >> 6) & 1) ^ 1;
        Some(n << 12 | immr << 6 | (nimms & 0x3f))
    }
}

/// `AArch64_AM::getFP32Imm` / `getFP64Imm`: the 8-bit form of an `fmov` immediate.
pub struct FpImm;

impl FpImm {
    /// Exponents the 3-bit field holds: `-3..=4`.
    const EXP: core::ops::RangeInclusive<i64> = -3..=4;

    fn pack(sign: u64, exp: i64, mantissa: u64) -> Option<i64> {
        if !Self::EXP.contains(&exp) {
            return None;
        }
        let e = ((exp + 3) & 7) ^ 4;
        Some((sign << 7) as i64 | e << 4 | mantissa as i64)
    }

    pub fn f32(bits: u64) -> Option<i64> {
        let sign = (bits >> 31) & 1;
        let exp = ((bits >> 23) & 0xff) as i64 - 127;
        let mantissa = bits & 0x7f_ffff;
        if mantissa & 0x7_ffff != 0 {
            return None;
        }
        Self::pack(sign, exp, mantissa >> 19)
    }

    pub fn f64(bits: u64) -> Option<i64> {
        let sign = (bits >> 63) & 1;
        let exp = ((bits >> 52) & 0x7ff) as i64 - 1023;
        let mantissa = bits & 0xf_ffff_ffff_ffff;
        if mantissa & 0xffff_ffff_ffff != 0 {
            return None;
        }
        Self::pack(sign, exp, mantissa >> 48)
    }
}

/// An operand a result node gives.
#[derive(Clone, Copy, Debug)]
enum Out {
    R(Reg),
    I(i64),
    /// A register and its shift (`arith_shifted_reg`: two machine operands).
    Rs(Reg, i64),
    B(BlockId),
    None,
}

impl Lower<'_, '_> {
    /// The value a `cond_br` of `m` tests against zero for equality, and whether it branches
    /// when equal: an `icmp eq` / `ne` folded into it whose right side is the constant zero.
    fn zero_test(&self, root: InstId, m: &Match) -> Option<(Val, bool)> {
        let func = self.f;
        if !matches!(func.op(root), Op::CondBr { .. }) {
            return None;
        }
        let i = func.def_of(func.args(root)[0])?;
        if !m.folded.contains(&i) {
            return None;
        }
        let eq = match func.op(i) {
            Op::ICmp(IPred::Eq) => true,
            Op::ICmp(IPred::Ne) => false,
            _ => return None,
        };
        let (x, z) = (func.args(i)[0], func.args(i)[1]);
        let c = func.def_of(z)?;
        let t = Mvt::try_from(func.ty(z)).ok()?;
        let zero = crate::codegen::machine::Constant::bits(func, c, t) == Some(0);
        (zero && !t.is_float()).then_some((x, eq))
    }

    pub fn emit_match(&mut self, root: InstId, m: &Match) -> Result<(), Error> {
        let into = match self.f.inst(root).results.first().map(|&r| self.slot(r)) {
            Some(Ok(super::Loc::Gpr(u) | super::Loc::Fpr(u))) => Some(u),
            _ => None,
        };
        let func = self.f;
        // a branch on a compare of a register with zero: `cbz` / `cbnz` (`AArch64ISelLowering`'s
        // `LowerBR_CC`), the compare not made
        if let Some((x, eq)) = self.zero_test(root, m) {
            let class = if matches!(self.mvt(x)?, Mvt::I64) { Class::GPR64 } else { Class::GPR32 };
            let r = self.read(x, Pool::TEMPS[0], class)?;
            let op = match (eq, class) {
                (true, Class::GPR64) => Opcode::CBZX,
                (true, _) => Opcode::CBZW,
                (false, Class::GPR64) => Opcode::CBNZX,
                (false, _) => Opcode::CBNZW,
            };
            let p = self.inst(op, &[A::R(r), A::Rel]);
            let Op::CondBr { then, .. } = *func.op(root) else { unreachable!("a zero test is a branch's") };
            self.fixups.push((p, then));
        }
        let out = if self.zero_test(root, m).is_some() { Out::None } else { self.emit_pattern(m, into)? };
        if func.inst(root).results.len() == 1 {
            let r = func.inst(root).results[0];
            match out {
                Out::R(reg) => self.write(r, reg)?,
                o => return Err(Error(alloc::format!("{:?}: a result {o:?}", func.op(root)))),
            }
        }
        if let Op::CondBr { then: tt, else_: f, .. } = *func.op(root) {
            let (ta, fa) = (func.branch_args(root, 0), func.branch_args(root, 1));
            let (t_free, f_free) = (self.edge_free(ta, tt), self.edge_free(fa, f));
            // the copies of a back edge before its header: the branch taken to them
            if let Some(&pad) = self.pad_at.get(&root) {
                let ((to, _), (other, values)) = self.pad_edge(root)?;
                if to == f && !self.flip_last(tt, f) {
                    // the branch to the true successor (its copies after the pad's), a jump to the
                    // pad after it
                    let (p, _) = self.fixups.pop().ok_or_else(|| Error("a conditional branch: no branch emitted".into()))?;
                    let j = self.inst(Opcode::B, &[A::Rel]);
                    self.asm.patch(j, pad);
                    let here = self.asm.here();
                    self.asm.patch(p, here);
                    self.pass(&values, other)?;
                    self.jump_last(other);
                    return Ok(());
                }
                let (p, _) = self.fixups.pop().ok_or_else(|| Error("a conditional branch: no branch emitted".into()))?;
                self.asm.patch(p, pad);
                self.pass(&values, other)?;
                self.jump_last(other);
                return Ok(());
            }
            if t_free && f_free {
                if !self.invert_last(tt, f) {
                    self.jump_last(f);
                }
                return Ok(());
            }
            // block arguments on the true edge alone: the opposite branch to the false successor,
            // the copies after it
            if f_free && self.flip_last(tt, f) {
                self.pass(ta, tt)?;
                self.jump_last(tt);
                return Ok(());
            }
            // moves on the false edge alone: the branch to the true successor as it is
            if t_free {
                self.pass(fa, f)?;
                self.jump_last(f);
                return Ok(());
            }
            // else the branch taken goes to the true edge's copies, placed after the false edge's
            let (p, to) = self.fixups.pop().ok_or_else(|| Error("a conditional branch: no branch emitted".into()))?;
            if to != tt {
                return Err(Error("a conditional branch not to its true successor".into()));
            }
            self.pass(fa, f)?;
            self.jump_to(f);
            let here = self.asm.here();
            self.asm.patch(p, here);
            self.pass(ta, tt)?;
            self.jump_last(tt);
        }
        Ok(())
    }

    fn emit_pattern(&mut self, m: &Match, into: Option<Reg>) -> Result<Out, Error> {
        let mut temps: Vec<Reg> = [Reg::X16, Reg::X17, Reg::X15, Reg::X7, Reg::X6, Reg::X5, Reg::X4].to_vec();
        // the argument registers past the temporaries, as `temps` takes `x4`-`x7`
        let mut ftemps: Vec<Reg> = Pool::FTEMPS.iter().copied().chain([Reg::D7, Reg::D6, Reg::D5, Reg::D4]).collect();
        if let Some(f) = &m.flags {
            self.emit_pattern(f, None)?;
        }
        self.emit_dst(&PATTERNS[m.pat].dst, m, &mut temps, &mut ftemps, into)
    }

    fn take(temps: &mut Vec<Reg>) -> Result<Reg, Error> {
        if temps.is_empty() {
            return Err(Error("out of temporaries".into()));
        }
        Ok(temps.remove(0))
    }

    fn reg_of(&mut self, v: Val, class: Class, temps: &mut Vec<Reg>, ftemps: &mut Vec<Reg>) -> Result<Reg, Error> {
        let t = if class.is_float() { Self::take(ftemps)? } else { Self::take(temps)? };
        self.read(v, t, class)
    }

    fn dst_operand(&mut self, d: &Dst<'_>, m: &Match, temps: &mut Vec<Reg>, ftemps: &mut Vec<Reg>, class: Option<Class>) -> Result<Out, Error> {
        Ok(match *d {
            // a value where no instruction operand says the class: the one it lives in
            DagDst::Ref(i) => match m.caps.get(usize::from(i)).copied().unwrap_or(Cap::None) {
                Cap::Val(v) => {
                    let own = self.mvt(v).ok().filter(|t| t.is_float()).map_or(Class::GPR64, super::Class::float);
                    Out::R(self.reg_of(v, class.unwrap_or(own), temps, ftemps)?)
                }
                Cap::Shifted(v, sh) => Out::Rs(self.reg_of(v, class.unwrap_or(Class::GPR64), temps, ftemps)?, sh),
                Cap::Imm(c) => Out::I(c),
                Cap::Cond(c) => Out::I(i64::from(c)),
                Cap::Bb(b) => Out::B(b),
                c => return Err(Error(alloc::format!("a result operand {c:?}"))),
            },
            DagDst::Int(n) => Out::I(n),
            DagDst::Phys(r) => Out::R(r),
            DagDst::XForm(x, inner) => match (x, self.dst_operand(inner, m, temps, ftemps, None)?) {
                (XForm::I32shiftA, Out::I(c)) => Out::I((32 - c) & 31),
                (XForm::I32shiftB, Out::I(c)) => Out::I(31 - c),
                (XForm::I64shiftA, Out::I(c)) => Out::I((64 - c) & 63),
                (XForm::I64shiftB, Out::I(c)) => Out::I(63 - c),
                (XForm::I64shiftSextI32, Out::I(c)) => Out::I((63 - c).min(31)),
                (XForm::LogicalImm32XFORM, Out::I(c)) => Out::I(Logical::encode(c.cast_unsigned() & u64::from(u32::MAX), 32).map_or(0, u64::cast_signed)),
                (XForm::LogicalImm64XFORM, Out::I(c)) => Out::I(Logical::encode(c.cast_unsigned(), 64).map_or(0, u64::cast_signed)),
                (XForm::Fpimm32XForm, Out::I(c)) => Out::I(FpImm::f32(c.cast_unsigned()).unwrap_or(0)),
                (XForm::Fpimm64XForm, Out::I(c)) => Out::I(FpImm::f64(c.cast_unsigned()).unwrap_or(0)),
                // `AArch64CC::getInvertedCondCode`: the low bit flipped
                (XForm::InvCondXFORM, Out::I(c)) => Out::I(c ^ 1),
                // a lane as one of narrower lanes
                (XForm::VecIndexX2 | XForm::VectorIndexHtoB | XForm::VectorIndexStoH, Out::I(c)) => Out::I(c * 2),
                (XForm::VecIndexX4 | XForm::VectorIndexStoB, Out::I(c)) => Out::I(c * 4),
                (x, o) => return Err(Error(alloc::format!("{x:?} of {o:?}"))),
            },
            DagDst::Extract(inner, _) | DagDst::SubregToReg(inner, _) | DagDst::Copy(inner) => self.dst_operand(inner, m, temps, ftemps, class)?,
            DagDst::Insert(base, inner, _) => match base {
                DagDst::ImplicitDef(_) => self.dst_operand(inner, m, temps, ftemps, class)?,
                _ => return Err(Error("INSERT_SUBREG into a value".into())),
            },
            DagDst::ImplicitDef(_) => Out::R(Self::take(temps)?),
            DagDst::Inst { .. } => self.emit_dst(d, m, temps, ftemps, None)?,
        })
    }

    fn emit_dst(&mut self, d: &Dst<'_>, m: &Match, temps: &mut Vec<Reg>, ftemps: &mut Vec<Reg>, into: Option<Reg>) -> Result<Out, Error> {
        let DagDst::Inst { op, kids, .. } = *d else { return self.dst_operand(d, m, temps, ftemps, None) };
        // `AArch64ExpandPseudo`: `ADDXrr` is `ADDXrs` with no shift.
        let (op, extra) = match super::isel::EXPAND.iter().find(|(p, _)| *p == op) {
            Some(&(_, real)) => (real, true),
            None => (op, false),
        };
        let desc = op.desc();
        let outs = usize::from(desc.outs);
        let mut ops: Vec<A> = Vec::new();
        let mut dst = None;
        let mut fixup = None;
        if outs == 1 {
            let c = desc.operands[0].class.ok_or_else(|| Error(alloc::format!("{}: a result without a class", op.name())))?;
            let unit = match into {
                Some(u) if u.is_fpr() == c.is_float() => u,
                _ if c.is_float() => Self::take(ftemps)?,
                _ => Self::take(temps)?,
            };
            dst = Some(c.of(unit));
            ops.push(A::R(c.of(unit)));
        }
        for k in kids {
            let o = desc.operands.get(ops.len()).copied();
            let out = self.dst_operand(k, m, temps, ftemps, o.and_then(|o| o.class))?;
            match out {
                Out::R(r) => ops.push(A::R(o.and_then(|o| o.class).map_or(r, |c| c.of(r)))),
                Out::Rs(r, sh) => {
                    ops.push(A::R(o.and_then(|o| o.class).map_or(r, |c| c.of(r))));
                    ops.push(A::I(sh));
                }
                Out::I(i) => ops.push(A::I(i)),
                Out::B(b) => {
                    fixup = Some(b);
                    ops.push(A::Rel);
                }
                Out::None => return Err(Error(alloc::format!("{}: an empty operand", op.name()))),
            }
        }
        if extra {
            ops.push(A::I(0));
        }
        if ops.len() != desc.operands.len() {
            return Err(Error(alloc::format!("{}: {} operands for {}", op.name(), ops.len(), desc.operands.len())));
        }
        // an operand tied to the result (`ins` into a vector it keeps the rest of): the value
        // copied into the result's register first, a register no other operand is in
        for &(a, b) in desc.tied {
            let (a, b) = (usize::from(a), usize::from(b));
            let (Some(&A::R(src)), Some(&A::R(d))) = (ops.get(a), ops.get(b)) else { continue };
            if src.unit() == d.unit() {
                continue;
            }
            let c = desc.operands[b].class.ok_or_else(|| Error(alloc::format!("{}: a tied result without a class", op.name())))?;
            let clash = ops.iter().enumerate().any(|(i, o)| i != a && i != b && matches!(o, A::R(r) if r.unit() == d.unit()));
            let d = if clash {
                let u = if c.is_float() { Self::take(ftemps)? } else { Self::take(temps)? };
                c.of(u)
            } else {
                d
            };
            self.copy(d, src);
            ops[a] = A::R(desc.operands[a].class.map_or(d, |k| k.of(d)));
            ops[b] = A::R(d);
            dst = Some(d);
        }
        let placed = self.inst(op, &ops);
        if let Some(b) = fixup {
            self.fixups.push((placed, b));
        }
        Ok(match dst {
            Some(r) => Out::R(r),
            None => Out::None,
        })
    }
}

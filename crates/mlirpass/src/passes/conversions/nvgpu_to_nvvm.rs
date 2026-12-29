//! `NvgpuToNvvm`：nvgpu 的浮点精度转换 → nvvm 打包转换指令（MLIR 的 `-convert-nvgpu-to-nvvm`，
//! `NVGPUToNVVM/NVGPUToNVVM.cpp` 的 `nvgpu.truncf` / `nvgpu.extf` 部分）。
//!
//! 标量、多维或长度不能整按 32 位寄存器打包的输入先补齐成一维向量（上游 `NVGPUFPCanonicalizePattern`），
//! 再按 32 位寄存器拆开，每两个元素调一条 `nvvm.convert.*x2.to.*x2`，结果拼回寄存器向量后 bitcast 成目标类型。
//! 其余 nvgpu op 暂不转换。

use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{FloatKind, Attr, AttrData, TypeData, OpId, Sym, Ty, ValueId};
use mlirformat::dialects::{arith, llvm, nvgpu, nvvm, vector};
use mlircontext::{At, StaticSingleAssignment};

use super::{Build, LlvmTypes};
use crate::{Pass, PassCx, PassError};

/// convert-nvgpu-to-nvvm
#[derive(Default)]
pub struct NvgpuToNvvm {
    types: LlvmTypes,
}

impl NvgpuToNvvm {
    pub fn new(types: LlvmTypes) -> Self {
        Self { types }
    }
}

impl Pass for NvgpuToNvvm {
    fn name(&self) -> &str {
        "convert-nvgpu-to-nvvm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| matches!(ssa.op(o).name(), "nvgpu.truncf" | "nvgpu.extf")).collect();
        let mut b = Build::new(ssa, cx.dialects());
        let t = self.types;
        for o in ops {
            if !b.ssa.op(o).exists() {
                continue;
            }
            let o = canonical(&mut b, o).unwrap_or(o);
            let mut e = Em { b: &mut b, t, at: At::Before(o) };
            if e.b.ssa.op(o).is::<nvgpu::TruncfOp>() {
                let _ = e.truncf(o);
            } else {
                let _ = e.extf(o);
            }
        }
        Ok(())
    }
}

/// 浮点类别（上游 `FPKind`）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    F32,
    Bf16,
    F16,
    F8,
    F6,
    F4,
}

fn kind(e: Ty) -> Option<Kind> {
    use FloatKind as F;
    let TypeData::Float(k) = e else { return None };
    Some(match k {
        F::F32 => Kind::F32,
        F::BF16 => Kind::Bf16,
        F::F16 => Kind::F16,
        F::F8E4M3FN | F::F8E5M2 | F::F8E8M0FNU => Kind::F8,
        F::F6E2M3FN | F::F6E3M2FN => Kind::F6,
        F::F4E2M1FN => Kind::F4,
        _ => return None,
    })
}

/// 位宽（浮点按种类，FloatKind::bits；向量按元素）
fn bits(e: Ty) -> i64 {
    i64::from(e.bit_width().unwrap_or(0))
}

/// 6 位按 8 位处理（上游 `getEffectiveBitWidth`）
fn eff(bw: i64) -> i64 {
    if bw == 6 { 8 } else { bw }
}

fn vec_of(n: i64, e: Ty) -> Ty {
    Type::vector(&[n], &[], e)
}

fn ext(name: &str, body: &str) -> Attr {
    AttrData::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from(String::from(name)), body: Some(Str::from(String::from(body))), params: Vec::new() }), ty: None }
}

fn int_array(v: &[i64]) -> Attr {
    Attribute::int_array(v)
}

/// 标量 / 多维 / 需补齐的输入先变成补齐的一维向量再转换（上游 `NVGPUFPCanonicalizePattern`）；改写了返回新的 nvgpu op
fn canonical(b: &mut Build<'_, '_>, o: OpId) -> Option<OpId> {
    let (input, out, trunc) = if let Some(r) = b.ssa.op(o).get::<nvgpu::TruncfOp>() {
        (r.in_, b.ssa.cfg().interners().legacy_type(r.out).clone(), true)
    } else {
        let r = b.ssa.op(o).get::<nvgpu::ExtfOp>()?;
        (r.in_, b.ssa.cfg().interners().legacy_type(r.out).clone(), false)
    };
    let in_ty = b.ty(input);
    let se = in_ty.element_type().clone().into_static();
    let de = out.element_type().clone().into_static();
    let (sb, db) = (bits(&se), bits(&de));
    let (es, ed) = (eff(sb), eff(db));
    let shape = in_ty.dims();
    let scalar = shape.is_none();
    let multi = shape.as_ref().is_some_and(|s| s.len() > 1);
    let n: i64 = shape.as_ref().map_or(1, |s| s.iter().product());
    let step = if trunc { es / ed } else { ed / es };
    if step == 0 {
        return None;
    }
    let cdiv = |x: i64, y: i64| (x + y - 1) / y;
    let padded = cdiv(cdiv(n * es, 32) * 32 / es, 1).max(cdiv(n * ed, 32) * 32 / ed);
    let padded = cdiv(padded, step) * step;
    let pad = padded != n;
    if !scalar && !multi && !pad {
        return None;
    }
    let at = At::Before(o);
    let mut v = input;
    if scalar {
        v = b.value(&vector::BroadcastOp { source: v, vector: b.ssa.cfg().interners().legacy_ty(&vec_of(1, se.clone())), ..Default::default() }, at);
    }
    if multi {
        v = b.value(&vector::ShapeCastOp { source: v, result: b.ssa.cfg().interners().legacy_ty(&vec_of(n, se.clone())), ..Default::default() }, at);
    }
    if pad {
        let pt = vec_of(padded, se.clone());
        let h_result = b.ssa.cfg().interners().legacy_ty(&pt);
        let zero = b.value(&arith::Constant { value: AttrData::Builtin { name: "dense".into(), body: "<0.000000e+00>".into(), ty: Some(pt.clone()) }, result: h_result, ..Default::default() }, at);
        v = b.value(&vector::InsertStridedSliceOp { value_to_store: v, dest: zero, offsets: int_array(&[0]), strides: int_array(&[1]), result: b.ssa.cfg().interners().legacy_ty(&pt), ..Default::default() }, at);
    }
    let ct = b.ssa.cfg().interners().legacy_ty(&vec_of(if pad { padded } else { n }, de.clone()));
    let new = if let Some(r) = b.ssa.op(o).get::<nvgpu::TruncfOp>() {
        b.op(&nvgpu::TruncfOp { in_: v, out: ct, ..r }, at)
    } else {
        let r = b.ssa.op(o).get::<nvgpu::ExtfOp>()?;
        b.op(&nvgpu::ExtfOp { in_: v, out: ct, ..r }, at)
    };
    let mut res = b.ssa.op(new).result(0);
    let after = At::Before(o);
    if pad {
        res = b.value(&vector::ExtractStridedSliceOp { source: res, offsets: int_array(&[0]), sizes: int_array(&[n]), strides: int_array(&[1]), result: b.ssa.cfg().interners().legacy_ty(&vec_of(n, de.clone())), ..Default::default() }, after);
    }
    if multi {
        res = b.value(&vector::ShapeCastOp { source: res, result: b.ssa.cfg().interners().legacy_ty(&out), ..Default::default() }, after);
    }
    if scalar {
        res = b.value(&vector::ExtractOp { source: res, static_position: Attribute::dense_i64(&[0]), result: b.ssa.cfg().interners().legacy_ty(&de), ..Default::default() }, after);
    }
    b.ssa.op_mut(o).replace(&[res]);
    Some(new)
}

/// 在固定位置依次建 llvm op 的小工具
struct Em<'x, 's, 'a> {
    b: &'x mut Build<'s, 'a>,
    t: LlvmTypes,
    at: At,
}

impl Em<'_, '_, '_> {
    fn put<T>(&mut self, op: &T) -> ValueId
    where
        for<'y> T: mlircontext::Op,
    {
        self.b.value(op, self.at)
    }

    fn c64(&mut self, v: i64) -> ValueId {
        self.put(&llvm::ConstantOp { value: Attribute::of_int(v.into(), Ty::I64), res: mlircontext::Ty::I64, ..Default::default() })
    }

    fn bc(&mut self, v: ValueId, res: Ty) -> ValueId {
        self.put(&llvm::BitcastOp { arg: v, res: self.b.ssa.cfg().interners().legacy_ty(&res), ..Default::default() })
    }

    fn undef(&mut self, res: Ty) -> ValueId {
        self.put(&llvm::UndefOp { res: self.b.ssa.cfg().interners().legacy_ty(&res), ..Default::default() })
    }

    /// `vec[idx]`（下标常量先建）
    fn get(&mut self, vec: ValueId, idx: i64) -> ValueId {
        let c = self.c64(idx);
        let res = self.b.ty(vec).element_type().clone().into_static();
        self.put(&llvm::ExtractElementOp { vector: vec, position: c, res: self.b.ssa.cfg().interners().legacy_ty(&res), ..Default::default() })
    }

    fn set(&mut self, vec: ValueId, v: ValueId, pos: ValueId) -> ValueId {
        let res = self.b.ty(vec);
        self.put(&llvm::InsertElementOp { vector: vec, value: v, position: pos, res: self.b.ssa.cfg().interners().legacy_ty(&res), ..Default::default() })
    }

    /// 两个相邻 i32 元素当 f32 取出：(lo, hi)
    fn f32_pair(&mut self, src: ValueId, base: i64) -> (ValueId, ValueId) {
        let a = self.get(src, base);
        let c = self.get(src, base + 1);
        let f = TypeData::Float(mlircontext::FloatKind::F32);
        (self.bc(a, f.clone()), self.bc(c, f))
    }

    /// 截断一组：`src` 为 i32 向量，`base` 起的元素（上游 `createTruncConversion`）
    #[allow(clippy::too_many_arguments)]
    fn trunc_one(&mut self, src: ValueId, base: i64, sk: Kind, dk: Kind, se: Ty, de: Ty, r: &nvgpu::TruncfOp, rnd: Attr, sat: Attr, random: Option<ValueId>) -> ValueId {
        let f16 = TypeData::Float(mlircontext::FloatKind::F16);
        let bf16 = TypeData::Float(mlircontext::FloatKind::BF16);
        let (i8t, i16t, i32t) = (Ty::I8, Ty::I16, Ty::I32);
        let relu = r.relu.clone();
        let res_of = |dk: Kind| if dk == Kind::F4 { Ty::I8 } else { Ty::I16 };
        if sk == Kind::F32 {
            let (lo, hi) = self.f32_pair(src, base);
            return match dk {
                Kind::F16 => {
                    let v = self.put(&nvvm::ConvertF32x2ToF16x2Op { src_hi: hi, src_lo: lo, random_bits: random, rnd: Some(rnd.clone()), sat: Some(sat.clone()), relu, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, f16)), ..Default::default() });
                    self.bc(v, i32t)
                }
                Kind::Bf16 => {
                    let v = self.put(&nvvm::ConvertF32x2ToBF16x2Op { src_hi: hi, src_lo: lo, random_bits: random, rnd: Some(rnd.clone()), sat: Some(sat.clone()), relu, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, bf16)), ..Default::default() });
                    self.bc(v, i32t)
                }
                Kind::F8 => self.put(&nvvm::ConvertF32x2ToF8x2Op { a: hi, b: lo, rnd: Some(rnd.clone()), sat: Some(sat.clone()), relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&i16t), ..Default::default() }),
                Kind::F6 => self.put(&nvvm::ConvertF32x2ToF6x2Op { a: hi, b: lo, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&i16t), ..Default::default() }),
                _ => self.put(&nvvm::ConvertF32x2ToF4x2Op { a: hi, b: lo, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&i8t), ..Default::default() }),
            };
        }
        let e = self.get(src, base);
        let packed = self.bc(e, vec_of(2, se.clone()));
        let dst = res_of(dk);
        match (sk, dk) {
            (Kind::F16, Kind::F8) => self.put(&nvvm::ConvertF16x2ToF8x2Op { a: packed, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
            (Kind::F16, Kind::F6) => self.put(&nvvm::ConvertF16x2ToF6x2Op { src: packed, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
            (Kind::F16, _) => self.put(&nvvm::ConvertF16x2ToF4x2Op { src: packed, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
            (_, Kind::F8) => self.put(&nvvm::ConvertBF16x2ToF8x2Op { src: packed, rnd: Some(rnd.clone()), sat: Some(sat.clone()), relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
            (_, Kind::F6) => self.put(&nvvm::ConvertBF16x2ToF6x2Op { src: packed, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
            _ => self.put(&nvvm::ConvertBF16x2ToF4x2Op { src: packed, relu, dst_ty: de.clone(), dst: self.b.ssa.cfg().interners().legacy_ty(&dst), ..Default::default() }),
        }
    }

    /// nvgpu.truncf（一维向量；上游 `lowerTruncf`）
    fn truncf(&mut self, o: OpId) -> Option<()> {
        let r = self.b.ssa.op(o).get::<nvgpu::TruncfOp>()?;
        let in_ty = self.b.ty(r.in_);
        let out = self.b.ssa.cfg().interners().legacy_type(r.out).clone();
        if in_ty.dims()?.len() != 1 || out.dims()?.len() != 1 {
            return None;
        }
        let mut se = in_ty.element_type().clone().into_static();
        let de = out.element_type().clone().into_static();
        let (mut sb, db) = (bits(&se), bits(&de));
        let n: i64 = in_ty.dims()?.iter().product();
        let rnd = r.rnd.clone().unwrap_or_else(|| ext("nvvm.fp_rnd_mode", "<rn>"));
        let sat = r.sat.clone().unwrap_or_else(|| ext("nvvm.sat_mode", "<satfinite>"));
        let conv_out = self.t.convert(&out);
        let conv_in = self.t.convert(&in_ty);
        let mut input = self.b.cast_to(r.in_, &conv_in, self.at);
        if sb == 64 {
            if db >= 16 {
                let v = self.put(&llvm::FPTruncOp { arg: input, res: self.b.ssa.cfg().interners().legacy_ty(&conv_out), ..Default::default() });
                let v = self.b.cast_to(v, &out, self.at);
                self.b.ssa.op_mut(o).replace(&[v]);
                return Some(());
            }
            let f32t = TypeData::Float(mlircontext::FloatKind::F32);
            input = self.put(&llvm::FPTruncOp { arg: input, res: self.b.ssa.cfg().interners().legacy_ty(&vec_of(n, f32t.clone())), ..Default::default() });
            se = f32t;
            sb = 32;
        }
        let ed = eff(db);
        let (src_i32, dst_i32) = (n * sb / 32, n * ed / 32);
        let src = self.bc(input, vec_of(src_i32, Ty::I32));
        let mut dst = self.undef(vec_of(dst_i32, Ty::I32));
        let (sk, dk) = (kind(&se)?, kind(&de)?);
        let ok = matches!((sk, dk), (Kind::F32, _) | (Kind::F16 | Kind::Bf16, Kind::F8 | Kind::F6 | Kind::F4)) && !matches!(dk, Kind::F32);
        if !ok || (sk == Kind::F32 && dk == Kind::F32) {
            return None;
        }
        let per_conv = if sk == Kind::F32 { 2 } else { 1 };
        let step = sb / ed;
        let result_bw = ed * 2;
        let convs = 32 / result_bw;
        for d in 0..dst_i32 {
            let s = d * step;
            let dc = self.c64(d);
            let v = if convs == 1 {
                self.trunc_one(src, s, sk, dk, &se, &de, &r, &rnd, &sat, r.random_bits)
            } else {
                let mut sub = self.undef(vec_of(convs, Type::int(result_bw as u32)));
                let mut ins = convs - 1;
                let mut cur = step;
                while cur > 0 {
                    cur -= per_conv;
                    let x = self.trunc_one(src, s + cur, sk, dk, &se, &de, &r, &rnd, &sat, None);
                    let c = self.c64(ins);
                    sub = self.set(sub, x, c);
                    ins -= 1;
                }
                self.bc(sub, Ty::I32)
            };
            dst = self.set(dst, v, dc);
        }
        let res = if dk == Kind::F6 {
            let i8v = self.bc(dst, vec_of(n, Ty::I8));
            self.put(&llvm::TruncOp { arg: i8v, res: self.b.ssa.cfg().interners().legacy_ty(&conv_out), ..Default::default() })
        } else {
            self.bc(dst, conv_out)
        };
        let res = self.b.cast_to(res, &out, self.at);
        self.b.ssa.op_mut(o).replace(&[res]);
        Some(())
    }

    /// 扩展一组（上游 `createExtConversion`）
    fn ext_one(&mut self, src: ValueId, sk: Kind, dk: Kind, se: Ty, relu: &Option<Attr>) -> ValueId {
        let f16 = TypeData::Float(mlircontext::FloatKind::F16);
        let bf16 = TypeData::Float(mlircontext::FloatKind::BF16);
        let relu = relu.clone();
        let st = se.clone();
        let v = match (sk, dk) {
            (Kind::F8, Kind::F16) => self.put(&nvvm::ConvertF8x2ToF16x2Op { src, src_type: st, relu, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, f16)), ..Default::default() }),
            (Kind::F8, _) => self.put(&nvvm::ConvertF8x2ToBF16x2Op { src, src_type: st, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, bf16)), ..Default::default() }),
            (Kind::F6, Kind::F16) => self.put(&nvvm::ConvertF6x2ToF16x2Op { src, src_type: st, relu, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, f16)), ..Default::default() }),
            (Kind::F6, _) => self.put(&nvvm::ConvertF6x2ToBF16x2Op { src, src_type: st, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, bf16)), ..Default::default() }),
            (_, Kind::F16) => self.put(&nvvm::ConvertF4x2ToF16x2Op { src, src_type: st, relu, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, f16)), ..Default::default() }),
            _ => self.put(&nvvm::ConvertF4x2ToBF16x2Op { src, src_type: st, dst: self.b.ssa.cfg().interners().legacy_ty(&vec_of(2, bf16)), ..Default::default() }),
        };
        self.bc(v, Ty::I32)
    }

    /// nvgpu.extf（一维向量；上游 `lowerExtf`）
    fn extf(&mut self, o: OpId) -> Option<()> {
        let r = self.b.ssa.op(o).get::<nvgpu::ExtfOp>()?;
        let in_ty = self.b.ty(r.in_);
        let out = self.b.ssa.cfg().interners().legacy_type(r.out).clone();
        if in_ty.dims()?.len() != 1 || out.dims()?.len() != 1 {
            return None;
        }
        let se = in_ty.element_type().clone().into_static();
        let de = out.element_type().clone().into_static();
        let (sb, db) = (bits(&se), bits(&de));
        let n: i64 = in_ty.dims()?.iter().product();
        let conv_out = self.t.convert(&out);
        let conv_in = self.t.convert(&in_ty);
        if sb >= 16 && db >= 32 {
            let mut v = self.b.cast_to(r.in_, &conv_in, self.at);
            if se != de {
                v = self.put(&llvm::FPExtOp { arg: v, res: self.b.ssa.cfg().interners().legacy_ty(&conv_out), ..Default::default() });
            }
            let v = self.b.cast_to(v, &out, self.at);
            self.b.ssa.op_mut(o).replace(&[v]);
            return Some(());
        }
        let fin = db >= 32;
        let inter = if !fin {
            de.clone()
        } else if matches!(se, TypeData::Float(FloatKind::F8E8M0FNU)) {
            TypeData::Float(mlircontext::FloatKind::BF16)
        } else {
            TypeData::Float(mlircontext::FloatKind::F16)
        };
        let ib = if fin { 16 } else { db };
        let es = eff(sb);
        let (sk, dk) = (kind(&se)?, kind(&inter)?);
        if !matches!(sk, Kind::F8 | Kind::F6 | Kind::F4) || !matches!(dk, Kind::F16 | Kind::Bf16) {
            return None;
        }
        let mut input = self.b.cast_to(r.in_, &conv_in, self.at);
        if sb == 6 {
            input = self.put(&llvm::ZExtOp { arg: input, res: self.b.ssa.cfg().interners().legacy_ty(&vec_of(n, Ty::I8)), ..Default::default() });
        }
        let (src_i32, dst_i32) = (n * es / 32, n * ib / 32);
        let src = self.bc(input, vec_of(src_i32, Ty::I32));
        let mut dst = self.undef(vec_of(dst_i32, Ty::I32));
        let mut d = 0;
        for s in 0..src_i32 {
            let w = self.get(src, s);
            if es == 8 {
                let halves = self.bc(w, vec_of(2, Ty::I16));
                for h in 0..2 {
                    let x = self.get(halves, h);
                    let pair = self.bc(x, vec_of(2, Ty::I8));
                    let v = self.ext_one(pair, sk, dk, &se, &r.relu);
                    let dc = self.c64(d);
                    dst = self.set(dst, v, dc);
                    d += 1;
                }
            } else {
                let bytes = self.bc(w, vec_of(4, Ty::I8));
                for k in 0..4 {
                    let x = self.get(bytes, k);
                    let v = self.ext_one(x, sk, dk, &se, &r.relu);
                    let dc = self.c64(d);
                    dst = self.set(dst, v, dc);
                    d += 1;
                }
            }
        }
        let res = if fin {
            let iv = self.bc(dst, vec_of(n, inter));
            self.put(&llvm::FPExtOp { arg: iv, res: self.b.ssa.cfg().interners().legacy_ty(&conv_out), ..Default::default() })
        } else {
            self.bc(dst, conv_out)
        };
        let res = self.b.cast_to(res, &out, self.at);
        self.b.ssa.op_mut(o).replace(&[res]);
        Some(())
    }
}


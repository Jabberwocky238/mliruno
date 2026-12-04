//! LLVM's `VNCoercion` for a load a wider store covers: where the load is in the store
//! (`analyzeLoadFromClobberingStore`) and the loaded bits taken out of the stored value
//! (`getValueForLoad`), built as LLVM's `IRBuilder` would (constants folded by its
//! `ConstantFolder`: a vector constant's bitcast to an integer stays an expression).
//!
//! Not (yet): pointers stored or loaded, a load clobbered by a wider load or a `memset` /
//! `memcpy`.

use alloc::boxed::Box;
use alloc::vec;

use super::super::fold;
use super::State;
use crate::ir::{BinOp, BlockId, CastOp, ConstExpr, ConstKind, Constant, Flags, Function, Inst, InstId, Op, Type, Value};

/// A pointer as a base and a constant byte offset (LLVM's `GetPointerBaseWithConstantOffset`).
fn base_offset(f: &Function, layout: &crate::codegen::Layout, p: &Value) -> (Value, i64) {
    let mut p = p.clone();
    let mut off: i64 = 0;
    loop {
        let (elem, base, idx) = match &p {
            Value::Inst(i) => match &f.inst(*i).op {
                Op::Gep { elem, .. } => (elem.clone(), f.inst(*i).args[0].clone(), f.inst(*i).args[1..].to_vec()),
                _ => break,
            },
            Value::Const(Constant { kind: ConstKind::Expr(e), .. }) => match &**e {
                ConstExpr::Gep { elem, base, indices, .. } => (elem.clone(), Value::Const(base.clone()), indices.iter().cloned().map(Value::Const).collect()),
                _ => break,
            },
            _ => break,
        };
        let Some(ints) = idx.iter().map(|v| fold::int(v.as_const()?).map(|(w, x)| crate::ir::sign_extend(x, w) as i64)).collect::<Option<alloc::vec::Vec<i64>>>() else { break };
        let Ok((o, _)) = layout.offset(&elem, &ints) else { break };
        off = off.wrapping_add(o);
        p = base;
    }
    (p, off)
}

/// A first-class aggregate (whose bits are not taken out of an integer).
fn aggregate(t: &Type) -> bool {
    matches!(t, Type::Array(..) | Type::Struct { .. } | Type::Named(_) | Type::Vector { scalable: true, .. })
}

impl State<'_> {
    /// Where in the value `store` stores the load `load` of `ty` at `ptr` reads, in bytes, if all
    /// it reads is in it.
    pub(super) fn covered(&self, f: &Function, store: InstId, ty: &Type, ptr: &Value) -> Option<u64> {
        let s = f.inst(store);
        let st = f.value_type(&s.args[0]);
        if aggregate(&st) || aggregate(ty) || matches!(st, Type::Ptr(_)) || matches!(ty, Type::Ptr(_)) {
            return None;
        }
        let (ss, ls) = (self.layout.bits(&st).ok()?, self.layout.bits(ty).ok()?);
        if ss % 8 != 0 || ls % 8 != 0 || ss < ls {
            return None;
        }
        let (sb, so) = base_offset(f, self.layout, &s.args[1]);
        let (lb, lo) = base_offset(f, self.layout, ptr);
        if sb != lb || so > lo || so + i64::from(ss / 8) < lo + i64::from(ls / 8) {
            return None;
        }
        Some((lo - so) as u64)
    }

    /// The bits of `src` from byte `offset` on as a value of `ty`, built before `at` in `b`.
    pub(super) fn bits_of(&mut self, f: &mut Function, src: Value, offset: u64, ty: &Type, b: BlockId, at: InstId) -> Option<Value> {
        let st = f.value_type(&src);
        let ss = u64::from(self.layout.bits(&st).ok()?.div_ceil(8));
        let ls = u64::from(self.layout.bits(ty).ok()?.div_ceil(8));
        let mut v = src;
        if !matches!(st, Type::Int(_)) {
            v = self.cast(f, CastOp::BitCast, v, Type::Int((ss * 8) as u32), b, at);
        }
        let shift = if self.layout.big_endian() { ss - ls - offset } else { offset } * 8;
        if shift != 0 {
            let w = (ss * 8) as u32;
            let k = Value::Const(Constant::int(w, u128::from(shift)));
            v = match v.as_const().and_then(|c| fold::bin(BinOp::LShr, c, k.as_const()?)) {
                Some(c) => Value::Const(c),
                None => self.put(f, Inst { op: Op::Bin(BinOp::LShr, Flags::default()), ty: Type::Int(w), args: vec![v, k], name: None }, b, at),
            };
        }
        if ls != ss {
            v = self.cast(f, CastOp::Trunc, v, Type::Int((ls * 8) as u32), b, at);
        }
        // coerceAvailableValueToLoadType
        if f.value_type(&v) != *ty {
            v = self.cast(f, CastOp::BitCast, v, ty.clone(), b, at);
        }
        Some(v)
    }

    /// `CreateCast` of LLVM's `IRBuilder`: a constant folded, but a vector bitcast to another
    /// shape left an expression.
    fn cast(&mut self, f: &mut Function, op: CastOp, v: Value, ty: Type, b: BlockId, at: InstId) -> Value {
        if let Some(c) = v.as_const() {
            let vector = matches!(c.ty, Type::Vector { .. }) || matches!(ty, Type::Vector { .. });
            if !(vector && op == CastOp::BitCast)
                && let Some(r) = fold::cast(op, c, &ty)
            {
                return Value::Const(r);
            }
            return Value::Const(Constant { ty, kind: ConstKind::Expr(Box::new(ConstExpr::Cast { op, v: c.clone() })) });
        }
        self.put(f, Inst { op: Op::Cast(op, Flags::default()), ty, args: vec![v], name: None }, b, at)
    }

    /// A new instruction before `at` in `b`.
    fn put(&mut self, f: &mut Function, inst: Inst, b: BlockId, at: InstId) -> Value {
        let n = f.new_inst(inst);
        let insts = &mut f.block_mut(b).insts;
        let k = insts.iter().position(|&x| x == at).unwrap_or(insts.len());
        insts.insert(k, n);
        self.uses.insert(f, n, b);
        Value::Inst(n)
    }
}

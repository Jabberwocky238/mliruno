//! core::arch 里经 `link_name = "llvm.…"` 声明的 LLVM 内建函数：在调用处展开。
//! 向量实参与结果在内存里（同 `simd()`），逐元素算。
//!
//! 已做：`fptosi.sat` / `fptoui.sat`（向量或标量，饱和转换，同 `as`）；`aarch64.crc32{,c}{b,h,w,x}`（写成内联汇编）；
//! `aarch64.{isb,dmb,dsb}`（按 `sy`）；`aarch64.neon.pmull64`（按位展开的无进位乘）；`aarch64.neon.{u,s}{max,min}p.*`（逐对取最值，逐元素）；
//! `aarch64.neon.sqdmulh.*`（两倍宽度里算再饱和）；`aarch64.neon.tbl1.*`（逐字节查表，越界取 0）。
//! 其余报"还不支持"。

use rustc_middle::mir::{Operand, Place};

use super::{FnCx, R, Repr, Val, gep_dyn};

impl<'a, 'tcx> FnCx<'a, 'tcx> {
    pub(super) fn llvm_intrinsic(&mut self, name: &str, args: &[rustc_span::Spanned<Operand<'tcx>>], dest: Place<'tcx>) -> R<()> {
        let base = name.split('.').take(2).collect::<Vec<_>>().join(".");
        match base.as_str() {
            "fptosi.sat" | "fptoui.sat" => {
                let signed = base == "fptosi.sat";
                let (dpv, dl) = self.place(dest)?;
                let sl = self.layout(self.operand_ty(&args[0].node));
                // 标量
                if let (Repr::Scalar(s), Repr::Scalar(ds)) = (self.repr(sl), self.repr(dl)) {
                    let x = self.imm(&args[0].node)?;
                    let (ft, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                    let v = self.float_to_int(&x, &ft, &tt, signed);
                    return self.store(Val::Imm(v), dpv.addr.as_deref(), dl);
                }
                // 向量
                let tcx = self.cx.tcx;
                if !sl.ty.is_simd() || !dl.ty.is_simd() {
                    return self.unsupported(format!("LLVM 内建函数 `llvm.{name}` 的实参"));
                }
                let (n, et) = sl.ty.simd_size_and_type(tcx);
                let (_, dt) = dl.ty.simd_size_and_type(tcx);
                let (Repr::Scalar(s), Repr::Scalar(ds)) = (self.repr(self.layout(et)), self.repr(self.layout(dt))) else {
                    return self.unsupported("SIMD 元素不是标量");
                };
                let Val::Mem(src) = self.operand(&args[0].node)? else { return self.unsupported("SIMD 向量不在内存里") };
                let Some(daddr) = dpv.addr.clone() else { return Ok(()) };
                let (ft, tt) = (self.mem_ty(s)?, self.mem_ty(ds)?);
                let (ssz, dsz) = (s.size(&self.cx).bytes(), ds.size(&self.cx).bytes());
                let isz = self.cx.isize_ty();
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let k = self.int_const(&isz, i as i128);
                    let a = self.emit(gep_dyn(&src, &k, &isz, ssz));
                    let x = self.load_scalar(&a, s)?;
                    vals.push(self.float_to_int(&x, &ft, &tt, signed));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let a = self.gep(&daddr, i as u64 * dsz);
                    self.store_scalar(&v, &a, ds)?;
                }
                Ok(())
            }
            // 屏障 `isb` / `dmb` / `dsb`（实参是屏障域）：一律用最强的 `sy`，总是对的
            "aarch64.isb" | "aarch64.dmb" | "aarch64.dsb" => {
                let insn = &name["aarch64.".len()..];
                self.emit_void(format!("llvm.inline_asm has_side_effects \"{insn} sy\", \"\"  : () -> ()"));
                Ok(())
            }
            // CRC32 / CRC32C：(crc: i32, 数据: i32 或 i64) -> i32，借内联汇编的通道写成一条指令
            _ if name.starts_with("aarch64.crc32") => {
                let insn = &name["aarch64.".len()..];
                if !matches!(insn, "crc32b" | "crc32h" | "crc32w" | "crc32x" | "crc32cb" | "crc32ch" | "crc32cw" | "crc32cx") {
                    return self.unsupported(format!("LLVM 内建函数 `llvm.{name}`"));
                }
                let wide = insn.ends_with('x');
                let crc = self.imm(&args[0].node)?;
                let data = self.imm(&args[1].node)?;
                let dt = if wide { "i64" } else { "i32" };
                let rm = if wide { "x10" } else { "w10" };
                let v = self.emit(format!(
                    "llvm.inline_asm \"{insn} w9, w9, {rm}\", \"={{x9}},{{x9}},{{x10}}\" {crc}, {data} : (i32, {dt}) -> i32"
                ));
                let (dpv, dl) = self.place(dest)?;
                self.store(Val::Imm(v), dpv.addr.as_deref(), dl)
            }
            // PMULL（64×64 → 128 位无进位乘）：按 b 的每一位，把 a 左移后异或进结果
            "aarch64.neon" if name == "aarch64.neon.pmull64" => {
                let a = self.imm(&args[0].node)?;
                let b = self.imm(&args[1].node)?;
                let a = self.emit(format!("llvm.zext {a} : i64 to i128"));
                let (zero, one) = (self.int_const("i64", 0), self.int_const("i64", 1));
                let mut acc = self.int_const("i128", 0);
                for i in 0..64 {
                    let k = self.int_const("i64", i);
                    let bit = self.emit(format!("llvm.lshr {b}, {k} : i64"));
                    let bit = self.emit(format!("llvm.and {bit}, {one} : i64"));
                    let mask = self.emit(format!("llvm.sub {zero}, {bit} : i64"));
                    let mask = self.emit(format!("llvm.sext {mask} : i64 to i128"));
                    let k = self.int_const("i128", i);
                    let t = self.emit(format!("llvm.shl {a}, {k} : i128"));
                    let t = self.emit(format!("llvm.and {t}, {mask} : i128"));
                    acc = self.emit(format!("llvm.xor {acc}, {t} : i128"));
                }
                let (dpv, _) = self.place(dest)?;
                let Some(daddr) = dpv.addr.clone() else { return Ok(()) };
                self.emit_void(format!("llvm.store {acc}, {daddr} {{alignment = 1 : i64}} : i128, !llvm.ptr"));
                Ok(())
            }
            // 逐对取最值（`{u,s}{max,min}p`）：结果前一半取 a 的相邻两元素，后一半取 b 的
            "aarch64.neon" if ["umaxp", "smaxp", "uminp", "sminp"].iter().any(|p| name.starts_with(&format!("aarch64.neon.{p}."))) => {
                let op = &name["aarch64.neon.".len()..][..5];
                let pred = match op {
                    "umaxp" => 8, // ugt
                    "smaxp" => 4, // sgt
                    "uminp" => 6, // ult
                    _ => 2,       // slt
                };
                let tcx = self.cx.tcx;
                let (dpv, dl) = self.place(dest)?;
                if !dl.ty.is_simd() {
                    return self.unsupported(format!("LLVM 内建函数 `llvm.{name}` 的结果"));
                }
                let (n, et) = dl.ty.simd_size_and_type(tcx);
                let Repr::Scalar(s) = self.repr(self.layout(et)) else { return self.unsupported("SIMD 元素不是标量") };
                let (Val::Mem(a), Val::Mem(b)) = (self.operand(&args[0].node)?, self.operand(&args[1].node)?) else {
                    return self.unsupported("SIMD 向量不在内存里");
                };
                let Some(daddr) = dpv.addr.clone() else { return Ok(()) };
                let t = self.mem_ty(s)?;
                let sz = s.size(&self.cx).bytes();
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let (src, j) = if i < n / 2 { (&a, 2 * i) } else { (&b, 2 * (i - n / 2)) };
                    let (pa, pb) = (self.gep(src, j * sz), self.gep(src, (j + 1) * sz));
                    let (x, y) = (self.load_scalar(&pa, s)?, self.load_scalar(&pb, s)?);
                    let c = self.emit(format!("\"llvm.icmp\"({x}, {y}) <{{predicate = {pred} : i64}}> : ({t}, {t}) -> i1"));
                    vals.push(self.emit(format!("llvm.select {c}, {x}, {y} : i1, {t}")));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let p = self.gep(&daddr, i as u64 * sz);
                    self.store_scalar(&v, &p, s)?;
                }
                Ok(())
            }
            // SQDMULH：(2·a·b) >> 宽度，饱和（只有 MIN·MIN 会溢出，取 MAX）；在两倍宽度里算
            "aarch64.neon" if name.starts_with("aarch64.neon.sqdmulh.") => {
                let tcx = self.cx.tcx;
                let (dpv, dl) = self.place(dest)?;
                if !dl.ty.is_simd() {
                    return self.unsupported(format!("LLVM 内建函数 `llvm.{name}` 的结果"));
                }
                let (n, et) = dl.ty.simd_size_and_type(tcx);
                let Repr::Scalar(s) = self.repr(self.layout(et)) else { return self.unsupported("SIMD 元素不是标量") };
                let (Val::Mem(a), Val::Mem(b)) = (self.operand(&args[0].node)?, self.operand(&args[1].node)?) else {
                    return self.unsupported("SIMD 向量不在内存里");
                };
                let Some(daddr) = dpv.addr.clone() else { return Ok(()) };
                let t = self.mem_ty(s)?;
                let sz = s.size(&self.cx).bytes();
                let w = sz * 8;
                let t2 = format!("i{}", w * 2);
                let sh = self.int_const(&t2, i128::from(w as u32) - 1);
                let max = self.int_const(&t2, (1i128 << (w - 1)) - 1);
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let (pa, pb) = (self.gep(&a, i * sz), self.gep(&b, i * sz));
                    let (x, y) = (self.load_scalar(&pa, s)?, self.load_scalar(&pb, s)?);
                    let x = self.emit(format!("llvm.sext {x} : {t} to {t2}"));
                    let y = self.emit(format!("llvm.sext {y} : {t} to {t2}"));
                    let p = self.emit(format!("llvm.mul {x}, {y} : {t2}"));
                    let p = self.emit(format!("llvm.ashr {p}, {sh} : {t2}"));
                    // icmp sgt = 4
                    let over = self.emit(format!("\"llvm.icmp\"({p}, {max}) <{{predicate = 4 : i64}}> : ({t2}, {t2}) -> i1"));
                    let p = self.emit(format!("llvm.select {over}, {max}, {p} : i1, {t2}"));
                    vals.push(self.emit(format!("llvm.trunc {p} : {t2} to {t}")));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let p = self.gep(&daddr, i as u64 * sz);
                    self.store_scalar(&v, &p, s)?;
                }
                Ok(())
            }
            // TBL（一张 16 字节的表）：r[i] = idx[i] < 16 ? 表[idx[i]] : 0
            "aarch64.neon" if name.starts_with("aarch64.neon.tbl1.") => {
                let tcx = self.cx.tcx;
                let (dpv, dl) = self.place(dest)?;
                if !dl.ty.is_simd() {
                    return self.unsupported(format!("LLVM 内建函数 `llvm.{name}` 的结果"));
                }
                let (n, et) = dl.ty.simd_size_and_type(tcx);
                let Repr::Scalar(s) = self.repr(self.layout(et)) else { return self.unsupported("SIMD 元素不是标量") };
                let (Val::Mem(tab), Val::Mem(idx)) = (self.operand(&args[0].node)?, self.operand(&args[1].node)?) else {
                    return self.unsupported("SIMD 向量不在内存里");
                };
                let Some(daddr) = dpv.addr.clone() else { return Ok(()) };
                let isz = self.cx.isize_ty();
                let (k15, k16, zero) = (self.int_const("i8", 15), self.int_const("i8", 16), self.int_const("i8", 0));
                let mut vals = Vec::with_capacity(n as usize);
                for i in 0..n {
                    let pi = self.gep(&idx, i);
                    let j = self.load_scalar(&pi, s)?;
                    // icmp ult = 6
                    let ok = self.emit(format!("\"llvm.icmp\"({j}, {k16}) <{{predicate = 6 : i64}}> : (i8, i8) -> i1"));
                    let jm = self.emit(format!("llvm.and {j}, {k15} : i8"));
                    let jz = self.emit(format!("llvm.zext {jm} : i8 to {isz}"));
                    let pt = self.emit(gep_dyn(&tab, &jz, &isz, 1));
                    let x = self.load_scalar(&pt, s)?;
                    vals.push(self.emit(format!("llvm.select {ok}, {x}, {zero} : i1, i8")));
                }
                for (i, v) in vals.into_iter().enumerate() {
                    let p = self.gep(&daddr, i as u64);
                    self.store_scalar(&v, &p, s)?;
                }
                Ok(())
            }
            _ => self.unsupported(format!("LLVM 内建函数 `llvm.{name}`")),
        }
    }
}

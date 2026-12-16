//! RISC-V 链接松弛（同 lld 的 `RISCV::relaxOnce` / `finalizeRelax`）。
//!
//! 每一轮按当前地址把可执行输入节里的重定位过一遍，算出各处能删掉的字节：
//! - `R_RISCV_ALIGN`：对齐用的 nop 只留够用的（关了松弛也做，同 lld）；
//! - `R_RISCV_CALL` / `CALL_PLT` 后跟 `R_RISCV_RELAX`：`auipc + jalr` 改成 `c.j`（rd = x0）、`c.jal`（只 RV32、rd = ra）
//!   或 `jal`；第 4 轮起删的字节只许变少，防止来回摆动；
//! - `R_RISCV_HI20` / `LO12_I` / `LO12_S` 后跟 `R_RISCV_RELAX`：值落在有符号 12 位内就删掉 `lui`、低位改用 x0
//!   （lld 缺省不开 `--relax-gp`，这里也不做相对 gp 的松弛）。
//!
//! 删了字节以后，节里的符号按"它之前删了多少"往前挪（lld 的 anchors），节变短，重新定地址再来一轮，直到不再变化；
//! - TLS（同 lld 的 `relaxTlsLe` 与 TLSDESC 的处理）：`TPREL_HI20` / `ADD` / `LO12_I` / `LO12_S` 后跟 `R_RISCV_RELAX`、值（符号在
//!   `PT_TLS` 里的偏移 + 加数，同 lld 取 `getVA`）落在有符号 12 位内：删掉 `lui` 与 `add`，低位改成相对 tp 的整条指令；
//!   `TLSDESC_HI20` 后跟 `R_RISCV_RELAX`：删掉 `auipc` 与 `ld`，值小时连 `lui` 也删。
//!
//! 最后改写节的内容、重定位的偏移与类型（[`Session::finalize_relax`]）。

use crate::{ElfArch, LinkArch};
use std::borrow::Cow;

use super::{Image, Rel, SHF_EXECINSTR, Session};
use crate::TargetError;

const EF_RISCV_RVC: u32 = 1;
const R_RISCV_JAL: u32 = 17;
const R_RISCV_CALL: u32 = 18;
const R_RISCV_CALL_PLT: u32 = 19;
const R_RISCV_HI20: u32 = 26;
const R_RISCV_LO12_I: u32 = 27;
const R_RISCV_LO12_S: u32 = 28;
const R_RISCV_ALIGN: u32 = 43;
const R_RISCV_RVC_JUMP: u32 = 45;
const R_RISCV_RELAX: u32 = 51;
const R_RISCV_32: u32 = 1;
const R_RISCV_TPREL_HI20: u32 = 29;
const R_RISCV_TPREL_LO12_I: u32 = 30;
const R_RISCV_TPREL_LO12_S: u32 = 31;
const R_RISCV_TPREL_ADD: u32 = 32;
const R_RISCV_TLSDESC_HI20: u32 = 62;
const R_RISCV_TLSDESC_LOAD_LO12: u32 = 63;
const R_RISCV_TLSDESC_ADD_LO12: u32 = 64;
const X_TP: u32 = 4;
/// 松弛删掉的 `TLSDESC_HI20`：不再写指令，仍给配对的低位部分提供值
pub(in crate::link) const R_RISCV_TLSDESC_HI20_GONE: u32 = 0x102;
/// 链接器内部的类型（同 lld 的 `INTERNAL_R_RISCV_X0REL_*`）：低 12 位改成相对 x0
pub(in crate::link) const R_RISCV_X0REL_I: u32 = 0x100;
pub(in crate::link) const R_RISCV_X0REL_S: u32 = 0x101;

/// 一个输入节的松弛状态（lld 的 `RelaxAux`）
pub(super) struct RelaxAux {
    /// 节里的重定位（关了松弛时不含 `R_RISCV_RELAX`）
    relocs: Vec<Rel>,
    /// 各重定位处为止累计删掉的字节
    deltas: Vec<u64>,
    /// 改成的类型（0 为不变）与要写的新指令
    types: Vec<u32>,
    writes: Vec<u32>,
    /// 改写后的内容与重定位（[`Session::finalize_relax`] 之后才有）
    pub(super) bytes: Option<Vec<u8>>,
    pub(super) out_relocs: Vec<Rel>,
}

impl RelaxAux {
    /// 节内偏移 `x` 之前删掉的字节（只算偏移小于 `x` 的重定位，同 lld 的 anchors）
    fn before(&self, x: u64) -> u64 {
        let k = self.relocs.partition_point(|r| r.offset < x);
        if k == 0 { 0 } else { self.deltas[k - 1] }
    }

    /// 一共删掉的字节
    pub(super) fn dropped(&self) -> u64 {
        self.deltas.last().copied().unwrap_or(0)
    }
}

/// 下一条重定位是同一处的 `R_RISCV_RELAX`
fn relaxable(relocs: &[Rel], i: usize) -> bool {
    relocs.get(i + 1).is_some_and(|r| r.r_type == R_RISCV_RELAX)
}

fn fits(v: i64, bits: u32) -> bool {
    let half = 1i64 << (bits - 1);
    (-half..half).contains(&v)
}

impl<A: LinkArch> Session<'_, A> {
    /// 第 `fi` 个文件第 `si` 节在映像里的字节数（松弛删掉的不算）
    pub(super) fn input_size(&self, fi: usize, si: usize) -> u64 {
        let size = self.files[fi].sections()[si].size;
        self.relaxed.get(&(fi, si)).map_or(size, |a| size - a.dropped())
    }

    /// 第 `fi` 个文件第 `si` 节里原偏移 `x` 松弛后的偏移
    pub(super) fn relaxed_offset(&self, fi: usize, si: usize, x: u64) -> u64 {
        self.relaxed.get(&(fi, si)).map_or(x, |a| x - a.before(x))
    }

    /// 松弛一轮（第 `pass` 轮，地址取 `img`）；返回有没有变化
    pub(super) fn relax_once(&mut self, img: &Image, pass: u32) -> Result<bool, TargetError> {
        if !self.arch.linker_relax() {
            return Ok(false);
        }
        if pass == 0 {
            for (&(fi, si), &(o, _)) in &img.place {
                if img.outs[o].flags & SHF_EXECINSTR == 0 {
                    continue;
                }
                let mut relocs = self.files[fi].relocs(si)?;
                if !self.relax {
                    relocs.retain(|r| r.r_type != R_RISCV_RELAX);
                }
                if !relocs.iter().any(|r| r.r_type == R_RISCV_ALIGN || r.r_type == R_RISCV_RELAX) {
                    continue;
                }
                let n = relocs.len();
                self.relaxed.insert((fi, si), RelaxAux { relocs, deltas: vec![0; n], types: vec![0; n], writes: Vec::new(), bytes: None, out_relocs: Vec::new() });
            }
        }
        let mut keys: Vec<(usize, usize)> = self.relaxed.keys().copied().collect();
        keys.sort_unstable();
        // 目标地址一律取上一轮的（`img` 与各节上一轮的删减；lld 在同一轮里就用已更新的符号值，只在临界处可能多一轮）
        let mut all_values = Vec::with_capacity(keys.len());
        for &(fi, si) in &keys {
            let aux = &self.relaxed[&(fi, si)];
            let mut values = Vec::with_capacity(aux.relocs.len());
            for r in &aux.relocs {
                let v = if matches!(
                    r.r_type,
                    R_RISCV_CALL | R_RISCV_CALL_PLT | R_RISCV_HI20 | R_RISCV_LO12_I | R_RISCV_LO12_S | R_RISCV_TPREL_HI20 | R_RISCV_TPREL_ADD | R_RISCV_TPREL_LO12_I | R_RISCV_TPREL_LO12_S | R_RISCV_TLSDESC_HI20
                ) {
                    Some(self.symbol_value(img, fi, r.sym)?.0.wrapping_add_signed(r.addend.unwrap_or(0)))
                } else {
                    None
                };
                values.push(v);
            }
            all_values.push(values);
        }
        let mut changed = false;
        for (key, values) in keys.into_iter().zip(all_values) {
            let mut aux = self.relaxed.remove(&key).expect("刚取的键");
            changed |= self.relax_section(img, pass, key, &mut aux, &values)?;
            self.relaxed.insert(key, aux);
        }
        Ok(changed)
    }

    /// 一个节的一轮（lld 的 `relax`）：`values` 是各重定位的目标地址（符号 + 加数）
    fn relax_section(&self, img: &Image, pass: u32, (fi, si): (usize, usize), aux: &mut RelaxAux, values: &[Option<u64>]) -> Result<bool, TargetError> {
        let f = self.files[fi];
        let bytes = f.bytes(si);
        let rvc = f.header().flags & EF_RISCV_RVC != 0;
        let rv32 = !self.arch.class64();
        let (o, at) = img.place[&(fi, si)];
        let sec_addr = img.outs[o].addr + at;
        aux.types.fill(0);
        aux.writes.clear();
        let mut delta = 0u64;
        let mut changed = false;
        let (mut tlsdesc_relax, mut to_le_short) = (false, false);
        let word = |off: u64| -> Result<u32, TargetError> {
            let b = bytes.get(off as usize..off as usize + 4).ok_or_else(|| TargetError::new(format!("{}：重定位越过节末尾", f.name())))?;
            Ok(u32::from_le_bytes(b.try_into().expect("4 字节")))
        };
        for i in 0..aux.relocs.len() {
            let r = aux.relocs[i];
            let loc = sec_addr + r.offset - delta;
            let cur = aux.deltas[i];
            let mut remove = 0u64;
            match r.r_type {
                R_RISCV_ALIGN => {
                    let addend = r.addend.unwrap_or(0) as u64;
                    let next = loc + addend;
                    let align = (addend + 2).next_power_of_two();
                    let aligned = loc.next_multiple_of(align);
                    if next < aligned {
                        return Err(TargetError::new(format!("{}：R_RISCV_ALIGN 的填充 {addend} 字节不够对齐到 {align}", f.name())));
                    }
                    remove = next - aligned;
                }
                R_RISCV_CALL | R_RISCV_CALL_PLT if relaxable(&aux.relocs, i) => {
                    let mut allowed = if pass < 4 { 6 } else { cur - delta };
                    let pair = bytes.get(r.offset as usize..r.offset as usize + 8).ok_or_else(|| TargetError::new(format!("{}：R_RISCV_CALL 越界", f.name())))?;
                    let rd = (u32::from_le_bytes(pair[4..8].try_into().expect("4 字节")) >> 7) & 0x1F;
                    let displace = values[i].expect("调用有目标").wrapping_sub(loc) as i64;
                    if allowed >= 6 && rvc && fits(displace, 12) && rd == 0 {
                        aux.types[i] = R_RISCV_RVC_JUMP;
                        aux.writes.push(0xA001); // c.j
                        allowed = 6;
                    } else if allowed >= 6 && rvc && fits(displace, 12) && rd == 1 && rv32 {
                        aux.types[i] = R_RISCV_RVC_JUMP;
                        aux.writes.push(0x2001); // c.jal
                        allowed = 6;
                    } else if allowed >= 4 && fits(displace, 21) {
                        aux.types[i] = R_RISCV_JAL;
                        aux.writes.push(0x6F | rd << 7); // jal
                        allowed = 4;
                    } else {
                        allowed = 0;
                    }
                    remove = allowed;
                }
                R_RISCV_HI20 | R_RISCV_LO12_I | R_RISCV_LO12_S if relaxable(&aux.relocs, i) => {
                    if fits(values[i].expect("有值") as i64, 12) {
                        match r.r_type {
                            R_RISCV_HI20 => {
                                aux.types[i] = R_RISCV_RELAX;
                                remove = 4;
                            }
                            R_RISCV_LO12_I => aux.types[i] = R_RISCV_X0REL_I,
                            _ => aux.types[i] = R_RISCV_X0REL_S,
                        }
                    }
                }
                R_RISCV_TPREL_HI20 | R_RISCV_TPREL_ADD | R_RISCV_TPREL_LO12_I | R_RISCV_TPREL_LO12_S if relaxable(&aux.relocs, i) => {
                    let v = values[i].expect("有值") as i64;
                    if fits(v, 12) {
                        let lo = v as u32 & 0xFFF;
                        match r.r_type {
                            R_RISCV_TPREL_HI20 | R_RISCV_TPREL_ADD => {
                                aux.types[i] = R_RISCV_RELAX;
                                remove = 4;
                            }
                            R_RISCV_TPREL_LO12_I => {
                                aux.types[i] = R_RISCV_32;
                                let w = (word(r.offset)? & !(31 << 15)) | X_TP << 15;
                                aux.writes.push((w & 0xF_FFFF) | lo << 20);
                            }
                            _ => {
                                aux.types[i] = R_RISCV_32;
                                let w = (word(r.offset)? & !(31 << 15)) | X_TP << 15;
                                aux.writes.push((w & !(0x7F << 25 | 0x1F << 7)) | (lo >> 5 & 0x7F) << 25 | (lo & 0x1F) << 7);
                            }
                        }
                    }
                }
                R_RISCV_TLSDESC_HI20 => {
                    tlsdesc_relax = relaxable(&aux.relocs, i);
                    to_le_short = tlsdesc_relax && fits(values[i].expect("有值") as i64, 12);
                    if tlsdesc_relax {
                        aux.types[i] = R_RISCV_TLSDESC_HI20_GONE;
                        remove = 4;
                    }
                }
                R_RISCV_TLSDESC_LOAD_LO12 if tlsdesc_relax => {
                    aux.types[i] = R_RISCV_RELAX;
                    remove = 4;
                }
                R_RISCV_TLSDESC_ADD_LO12 if to_le_short => {
                    aux.types[i] = R_RISCV_RELAX;
                    remove = 4;
                }
                _ => {}
            }
            delta += remove;
            if delta != cur {
                aux.deltas[i] = delta;
                changed = true;
            }
        }
        Ok(changed)
    }

    /// 定稿（lld 的 `finalizeRelax`）：删字节、写新指令，重定位挪偏移、换类型
    pub(super) fn finalize_relax(&mut self) {
        for (&(fi, si), aux) in &mut self.relaxed {
            let old = self.files[fi].bytes(si);
            let mut out = Vec::with_capacity(old.len() - aux.dropped() as usize);
            let (mut offset, mut delta, mut writes) = (0usize, 0u64, 0usize);
            for (i, r) in aux.relocs.iter().enumerate() {
                let remove = aux.deltas[i] - delta;
                delta = aux.deltas[i];
                if remove == 0 && aux.types[i] == 0 {
                    continue;
                }
                let at = r.offset as usize;
                out.extend_from_slice(&old[offset..at]);
                let mut skip = 0u64;
                if r.r_type == R_RISCV_ALIGN {
                    let addend = r.addend.unwrap_or(0) as u64;
                    if remove % 4 != 0 || addend % 4 != 0 {
                        // 删到了 4 字节 nop 中间：剩下的重新写成 nop 序列
                        skip = addend - remove;
                        let mut j = 0;
                        while j + 4 <= skip {
                            out.extend_from_slice(&0x0000_0013u32.to_le_bytes());
                            j += 4;
                        }
                        if j != skip {
                            out.extend_from_slice(&0x0001u16.to_le_bytes()); // c.nop
                        }
                    }
                } else {
                    match aux.types[i] {
                        R_RISCV_RVC_JUMP => {
                            skip = 2;
                            out.extend_from_slice(&(aux.writes[writes] as u16).to_le_bytes());
                            writes += 1;
                        }
                        R_RISCV_JAL | R_RISCV_32 => {
                            skip = 4;
                            out.extend_from_slice(&aux.writes[writes].to_le_bytes());
                            writes += 1;
                        }
                        _ => {}
                    }
                }
                // 整 4 字节地删 ALIGN 的 nop：跳过开头 `remove` 字节，剩下的随后原样复制
                offset = at + (skip + remove) as usize;
            }
            out.extend_from_slice(&old[offset..]);
            // 重定位：同一处的一组按它前面删掉的字节一起挪
            let mut rels = Vec::with_capacity(aux.relocs.len());
            for (i, r) in aux.relocs.iter().enumerate() {
                let mut r = *r;
                r.offset -= aux.before(r.offset);
                // 改写成整条指令的 TPREL 低位部分保留原类型，之后照常按线程指针偏移套用（lld 改成 R_RISCV_NONE，即"不换类型"）
                match aux.types[i] {
                    0 | R_RISCV_32 => {}
                    t => r.r_type = t,
                }
                rels.push(r);
            }
            aux.bytes = Some(out);
            aux.out_relocs = rels;
        }
    }

    /// 第 `fi` 个文件第 `si` 节的内容与重定位（松弛过的取改写后的）
    pub(super) fn section_data(&self, fi: usize, si: usize) -> Result<(Cow<'_, [u8]>, Vec<Rel>), TargetError> {
        if let Some(aux) = self.relaxed.get(&(fi, si))
            && let Some(b) = &aux.bytes
        {
            return Ok((Cow::Borrowed(b.as_slice()), aux.out_relocs.clone()));
        }
        Ok((Cow::Borrowed(self.files[fi].bytes(si)), self.files[fi].relocs(si)?))
    }
}

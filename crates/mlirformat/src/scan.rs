//! 跳过 region 时的成块扫描：一次看 16 个字节里有没有 `"` `/` `{` `}`。
//!
//! aarch64 上用 NEON（基线特性，不必探测）；`text` 里的 `unsafe` 只在这个文件。别的目标没有这一层，
//! 调用方照旧按 8 字节（SWAR）看。

use crate::Cursor;

impl Cursor<'_, '_> {
    /// 从 `pos` 起成块（16 字节）跳过不含 `"` `/` `{` `}` 的部分，返回停下的位置：那里起的 16 个字节里有其中之一，
    /// 或剩下不足 16 字节。不改变调用方逐字节处理的结果，只是少走几步
    #[cfg(target_arch = "aarch64")]
    #[inline]
    pub(crate) fn skip_plain(b: &[u8], mut pos: usize) -> usize {
        use core::arch::aarch64::{vceqq_u8, vdupq_n_u8, vld1q_u8, vmaxvq_u8, vorrq_u8};
        while let Some(chunk) = b.get(pos..pos + 16) {
            // SAFETY: NEON 是 aarch64 的基线特性；`chunk` 恰有 16 个字节可读
            let hit = unsafe {
                let v = vld1q_u8(chunk.as_ptr());
                let quote_or_slash = vorrq_u8(vceqq_u8(v, vdupq_n_u8(b'"')), vceqq_u8(v, vdupq_n_u8(b'/')));
                let brace = vorrq_u8(vceqq_u8(v, vdupq_n_u8(b'{')), vceqq_u8(v, vdupq_n_u8(b'}')));
                vmaxvq_u8(vorrq_u8(quote_or_slash, brace)) != 0
            };
            if hit {
                break;
            }
            pos += 16;
        }
        pos
    }

    /// 没有成块扫描的目标：原地不动
    #[cfg(not(target_arch = "aarch64"))]
    #[inline]
    pub(crate) fn skip_plain(_: &[u8], pos: usize) -> usize {
        pos
    }
}

#[cfg(test)]
mod tests {
    /// 停下的位置之前没有四种字符，且停在 16 字节块的边界上（相对起点）
    #[test]
    fn skip_plain_stops_before_specials() {
        let text = "abcdefghijklmnopqrstuvwxyz0123456789 %arg0 = arith.addi %a, %b : i64\n";
        for special in [b'"', b'/', b'{', b'}'] {
            for at in 0..80 {
                for start in 0..20 {
                    let mut b: alloc::vec::Vec<u8> = text.bytes().cycle().take(120).collect();
                    b[at] = special;
                    let end = super::Cursor::skip_plain(&b, start);
                    assert!(end >= start && (end - start) % 16 == 0);
                    assert!(!b[start..end].contains(&special), "at {at} start {start} end {end}");
                    if cfg!(target_arch = "aarch64") && at >= start {
                        assert!(end <= at && at < end + 16, "at {at} start {start} end {end}");
                    }
                }
            }
        }
        let plain: alloc::vec::Vec<u8> = text.bytes().cycle().take(100).collect();
        let end = super::Cursor::skip_plain(&plain, 3);
        assert!(end <= plain.len() && if cfg!(target_arch = "aarch64") { plain.len() - end < 16 } else { end == 3 });
    }
}

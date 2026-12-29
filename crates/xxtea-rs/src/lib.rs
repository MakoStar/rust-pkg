//! XXTEA 解密纯 Rust 实现
//!
//! 本实现基于 Ma Bingyao 的 C# 代码移植（MIT 许可证）。
//! 移植及后续修改同样采用 MIT 许可证。

// ============================================================================
// 原始 MIT 许可证（来自 Ma Bingyao 的 C# 实现）
// ============================================================================
/*
The MIT License (MIT)

Copyright (c) 2008-2016 Ma Bingyao <mabingyao@gmail.com>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
*/
// ============================================================================

const DELTA: u32 = 0x9E3779B9;

fn mx(sum: u32, y: u32, z: u32, p: usize, e: u32, k: &[u32]) -> u32 {
    ((z >> 5) ^ (y << 2)).wrapping_add((y >> 3) ^ (z << 4))
        ^ (sum ^ y).wrapping_add(k[(p & 3) ^ (e as usize)] ^ z)
}

fn decrypt_u32(mut v: Vec<u32>, k: &[u32]) -> Vec<u32> {
    let n: usize = v.len() - 1;
    if n < 1 {
        return v;
    }
    let q: usize = 6 + 52 / (n + 1);
    let mut y: u32 = v[0];
    let mut sum: u32 = (q as u32).wrapping_mul(DELTA);
    while sum != 0 {
        let e: u32 = (sum >> 2) & 3;
        for p in (0..=n).rev() {
            let z: u32 = if p == 0 { v[n] } else { v[p - 1] };
            let mx_val: u32 = mx(sum, y, z, p, e, k);
            if p == n {
                v[n] = v[n].wrapping_sub(mx_val);
                y = v[n];
            } else {
                v[p] = v[p].wrapping_sub(mx_val);
                y = v[p];
            }
        }
        sum = sum.wrapping_sub(DELTA);
    }
    v
}

fn to_u32_array(data: &[u8], include_length: bool) -> Vec<u32> {
    let len: usize = data.len();
    let n: usize = if len % 4 == 0 { len / 4 } else { len / 4 + 1 };
    let mut result: Vec<u32> = if include_length {
        vec![0u32; n + 1]
    } else {
        vec![0u32; n]
    };
    for (i, &byte) in data.iter().enumerate() {
        result[i >> 2] |= (byte as u32) << ((i & 3) << 3);
    }
    if include_length {
        result[n] = len as u32;
    }
    result
}

fn to_byte_array(data: &[u32], include_length: bool) -> Option<Vec<u8>> {
    let total_bytes: usize = data.len() << 2;
    if include_length {
        let m: usize = data[data.len() - 1] as usize;
        let n: usize = total_bytes - 4;
        if m < n - 3 || m > n {
            return None;
        }
        let result_len: usize = m;
        let mut result: Vec<u8> = vec![0u8; result_len];
        for i in 0..result_len {
            result[i] = (data[i >> 2] >> ((i & 3) << 3)) as u8;
        }
        Some(result)
    } else {
        let mut result: Vec<u8> = vec![0u8; total_bytes];
        for i in 0..total_bytes {
            result[i] = (data[i >> 2] >> ((i & 3) << 3)) as u8;
        }
        Some(result)
    }
}

fn fix_key(key: &[u8]) -> Vec<u8> {
    let mut fixed: Vec<u8> = vec![0u8; 16];
    let len: usize = key.len().min(16);
    fixed[..len].copy_from_slice(&key[..len]);
    fixed
}

pub fn decrypt(data: &[u8], key: &[u8; 16]) -> Option<Vec<u8>> {
    if data.is_empty() {
        return Some(Vec::new());
    }
    if data.len() < 8 || data.len() % 4 != 0 {
        return Some(data.to_vec());
    }

    let v: Vec<u32> = to_u32_array(data, false);
    let fixed_key: Vec<u8> = fix_key(key);
    let k: Vec<u32> = to_u32_array(&fixed_key, false);
    let decrypted: Vec<u32> = decrypt_u32(v, &k);
    to_byte_array(&decrypted, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decrypt_empty() {
        let key: [u8; 16] = [0u8; 16];
        assert_eq!(decrypt(&[], &key), Some(Vec::new()));
    }

    #[test]
    fn test_decrypt_short_data() {
        let key: [u8; 16] = [0u8; 16];
        let data: Vec<u8> = vec![1, 2, 3, 4, 5, 6, 7];
        assert_eq!(decrypt(&data, &key), Some(data));
    }
}

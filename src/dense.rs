//! 稠密矩阵的参考算法。

use std::fmt;

/// 矩阵乘法输入的形状错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatmulError {
    /// 某个矩阵的元素数量超出了 `usize` 范围。
    DimensionOverflow,
    /// 切片长度与指定的矩阵形状不符。
    LengthMismatch {
        /// 矩阵名称：`A`、`B` 或 `C`。
        matrix: &'static str,
        /// 形状要求的元素数量。
        expected: usize,
        /// 实际切片长度。
        actual: usize,
    },
}

impl fmt::Display for MatmulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionOverflow => write!(f, "matrix dimensions overflow usize"),
            Self::LengthMismatch {
                matrix,
                expected,
                actual,
            } => {
                write!(f, "{matrix} requires {expected} elements, got {actual}")
            }
        }
    }
}

impl std::error::Error for MatmulError {}

/// 计算 `C = A × B`，覆盖原来的 `C`。
///
/// `A` 的形状为 `m × k`，`B` 为 `k × n`，`C` 为 `m × n`。
/// 所有切片均为连续行主序，不支持转置、步长或广播。函数不分配内存，
/// 使用安全、单线程的 `i-p-j` 标量循环，作为后续优化的参考基线。
/// 浮点运算遵循 `f64` 语义，不拒绝 NaN 或无穷大。
///
/// # Errors
///
/// 形状乘积溢出或切片长度不符时返回 [`MatmulError`]，且不修改 `C`。
/// 空维度合法；当 `k == 0` 时，将非空的 `C` 填为零。
///
/// # Examples
///
/// ```
/// use matrix_algorithms::dense::matmul;
///
/// let a = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]; // 2 × 3
/// let b = [7.0, 8.0, 9.0, 10.0, 11.0, 12.0]; // 3 × 2
/// let mut c = [0.0; 4];
/// matmul(&a, &b, &mut c, 2, 3, 2)?;
/// assert_eq!(c, [58.0, 64.0, 139.0, 154.0]);
/// # Ok::<(), matrix_algorithms::dense::MatmulError>(())
/// ```
pub fn matmul(
    a: &[f64],
    b: &[f64],
    c: &mut [f64],
    m: usize,
    k: usize,
    n: usize,
) -> Result<(), MatmulError> {
    let a_len = m.checked_mul(k).ok_or(MatmulError::DimensionOverflow)?;
    let b_len = k.checked_mul(n).ok_or(MatmulError::DimensionOverflow)?;
    let c_len = m.checked_mul(n).ok_or(MatmulError::DimensionOverflow)?;
    for (matrix, expected, actual) in [
        ("A", a_len, a.len()),
        ("B", b_len, b.len()),
        ("C", c_len, c.len()),
    ] {
        if actual != expected {
            return Err(MatmulError::LengthMismatch {
                matrix,
                expected,
                actual,
            });
        }
    }

    c.fill(0.0);
    if m == 0 || k == 0 || n == 0 {
        return Ok(());
    }
    for i in 0..m {
        for p in 0..k {
            let a_ip = a[i * k + p];
            for j in 0..n {
                c[i * n + j] += a_ip * b[p * n + j];
            }
        }
    }
    Ok(())
}

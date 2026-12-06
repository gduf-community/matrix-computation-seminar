//! 用于正确性验证和数值实验的 `f64` 矩阵。
//!
//! 所有矩阵采用连续行主序。生成器按需创建数据，不读取网络或大体积文件。
//! [`standard_cases`] 提供小规模语料；大规模实验应单独调用所需生成器。
//! 谱参数描述精确算术下的构造目标，不能代替对浮点结果的秩/正定性判定。

use std::fmt;

/// 测试数据构造失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatrixError {
    /// 形状或组合维度超出 `usize`。
    DimensionOverflow,
    /// 无法为矩阵预留内存。
    AllocationFailed,
    /// 数据长度和形状不一致。
    LengthMismatch { expected: usize, actual: usize },
    /// 输入不满足生成器的数学条件，或生成值不是有限数。
    InvalidParameter(&'static str),
}

impl fmt::Display for MatrixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionOverflow => write!(f, "matrix dimensions overflow usize"),
            Self::AllocationFailed => write!(f, "unable to reserve matrix storage"),
            Self::LengthMismatch { expected, actual } => {
                write!(f, "matrix requires {expected} elements, got {actual}")
            }
            Self::InvalidParameter(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for MatrixError {}

/// 带形状的测试矩阵；不是生产算法的矩阵容器或后端接口。
#[derive(Debug, Clone, PartialEq)]
pub struct TestMatrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl TestMatrix {
    /// 检查长度后接收数据。允许 NaN/无穷大，供特殊值行为测试使用。
    pub fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Result<Self, MatrixError> {
        let expected = rows
            .checked_mul(cols)
            .ok_or(MatrixError::DimensionOverflow)?;
        if data.len() != expected {
            return Err(MatrixError::LengthMismatch {
                expected,
                actual: data.len(),
            });
        }
        Ok(Self { rows, cols, data })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }
}

fn generate(
    rows: usize,
    cols: usize,
    mut entry: impl FnMut(usize, usize) -> f64,
) -> Result<TestMatrix, MatrixError> {
    let len = rows
        .checked_mul(cols)
        .ok_or(MatrixError::DimensionOverflow)?;
    let mut data = Vec::new();
    data.try_reserve_exact(len)
        .map_err(|_| MatrixError::AllocationFailed)?;
    for index in 0..len {
        let value = entry(index / cols, index % cols);
        if !value.is_finite() {
            return Err(MatrixError::InvalidParameter(
                "generated value is not finite",
            ));
        }
        data.push(value);
    }
    TestMatrix::from_vec(rows, cols, data)
}

fn finite(values: &[f64]) -> Result<(), MatrixError> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(MatrixError::InvalidParameter("parameters must be finite"));
    }
    Ok(())
}

/// 全零矩阵，包括合法的空维度。
pub fn zeros(rows: usize, cols: usize) -> Result<TestMatrix, MatrixError> {
    generate(rows, cols, |_, _| 0.0)
}

/// 常值矩阵；非空全一矩阵的秩为一。
pub fn constant(rows: usize, cols: usize, value: f64) -> Result<TestMatrix, MatrixError> {
    finite(&[value])?;
    generate(rows, cols, |_, _| value)
}

pub fn identity(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| f64::from(i == j))
}

pub fn diagonal(values: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(values)?;
    generate(values.len(), values.len(), |i, j| {
        if i == j { values[i] } else { 0.0 }
    })
}

/// 第 `i` 行在第 `order[i]` 列为一；order 必须是 0..n 的排列。
pub fn permutation(order: &[usize]) -> Result<TestMatrix, MatrixError> {
    let mut seen = vec![false; order.len()];
    for &index in order {
        if index >= order.len() || seen[index] {
            return Err(MatrixError::InvalidParameter("order is not a permutation"));
        }
        seen[index] = true;
    }
    generate(order.len(), order.len(), |i, j| f64::from(order[i] == j))
}

/// 对角线为 2、严格三角部分为 1 的上/下三角矩阵。
pub fn triangular(n: usize, upper: bool) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if i == j {
            2.0
        } else if (upper && i < j) || (!upper && i > j) {
            1.0
        } else {
            0.0
        }
    })
}

pub fn tridiagonal(n: usize, lower: f64, diag: f64, upper: f64) -> Result<TestMatrix, MatrixError> {
    finite(&[lower, diag, upper])?;
    generate(n, n, |i, j| {
        if i == j {
            diag
        } else if i > j && i - j == 1 {
            lower
        } else if j > i && j - i == 1 {
            upper
        } else {
            0.0
        }
    })
}

/// 由首列和首行指定 Toeplitz 矩阵；非空时两者的首元素必须相等。
pub fn toeplitz(column: &[f64], row: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(column)?;
    finite(row)?;
    if !column.is_empty() && !row.is_empty() && column[0] != row[0] {
        return Err(MatrixError::InvalidParameter(
            "Toeplitz first entries must agree",
        ));
    }
    generate(column.len(), row.len(), |i, j| {
        if i >= j { column[i - j] } else { row[j - i] }
    })
}

/// `A[i,j] = values[i+j]`；非空时 values 长度为 rows+cols-1。
pub fn hankel(rows: usize, cols: usize, values: &[f64]) -> Result<TestMatrix, MatrixError> {
    let expected = if rows == 0 || cols == 0 {
        0
    } else {
        rows.checked_add(cols - 1)
            .ok_or(MatrixError::DimensionOverflow)?
    };
    if values.len() != expected {
        return Err(MatrixError::LengthMismatch {
            expected,
            actual: values.len(),
        });
    }
    finite(values)?;
    generate(rows, cols, |i, j| values[i + j])
}

/// 首行为 row，每行相对前一行循环右移一位。
pub fn circulant(row: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(row)?;
    generate(row.len(), row.len(), |i, j| {
        let index = if j >= i { j - i } else { row.len() - (i - j) };
        row[index]
    })
}

/// 对称箭头矩阵，spokes 指定第 0 行/列除对角线之外的元素。
pub fn arrowhead(diag: &[f64], spokes: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(diag)?;
    finite(spokes)?;
    if spokes.len() != diag.len().saturating_sub(1) {
        return Err(MatrixError::InvalidParameter(
            "arrowhead spoke count must be n-1",
        ));
    }
    generate(diag.len(), diag.len(), |i, j| {
        if i == j {
            diag[i]
        } else if i == 0 {
            spokes[j - 1]
        } else if j == 0 {
            spokes[i - 1]
        } else {
            0.0
        }
    })
}

pub fn block_diagonal(blocks: &[TestMatrix]) -> Result<TestMatrix, MatrixError> {
    let rows = blocks
        .iter()
        .try_fold(0usize, |sum, b| sum.checked_add(b.rows))
        .ok_or(MatrixError::DimensionOverflow)?;
    let cols = blocks
        .iter()
        .try_fold(0usize, |sum, b| sum.checked_add(b.cols))
        .ok_or(MatrixError::DimensionOverflow)?;
    let mut result = zeros(rows, cols)?;
    let (mut row, mut col) = (0, 0);
    for block in blocks {
        finite(&block.data)?;
        if block.rows == 0 || block.cols == 0 {
            row += block.rows;
            col += block.cols;
            continue;
        }
        for i in 0..block.rows {
            for j in 0..block.cols {
                result.data[(row + i) * cols + col + j] = block.data[i * block.cols + j];
            }
        }
        row += block.rows;
        col += block.cols;
    }
    Ok(result)
}

pub fn kronecker(a: &TestMatrix, b: &TestMatrix) -> Result<TestMatrix, MatrixError> {
    finite(a.as_slice())?;
    finite(b.as_slice())?;
    let rows = a
        .rows
        .checked_mul(b.rows)
        .ok_or(MatrixError::DimensionOverflow)?;
    let cols = a
        .cols
        .checked_mul(b.cols)
        .ok_or(MatrixError::DimensionOverflow)?;
    generate(rows, cols, |i, j| {
        a.data[(i / b.rows) * a.cols + j / b.cols] * b.data[(i % b.rows) * b.cols + j % b.cols]
    })
}

pub fn hilbert(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| 1.0 / (i as f64 + j as f64 + 1.0))
}

/// Hilbert 矩阵的第一行替换为全一。
pub fn lotkin(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if i == 0 {
            1.0
        } else {
            1.0 / (i as f64 + j as f64 + 1.0)
        }
    })
}

/// 按升幂排列，`A[i,j] = nodes[i]^j`。
pub fn vandermonde(nodes: &[f64], cols: usize) -> Result<TestMatrix, MatrixError> {
    finite(nodes)?;
    if cols > i32::MAX as usize {
        return Err(MatrixError::InvalidParameter(
            "too many Vandermonde columns",
        ));
    }
    generate(nodes.len(), cols, |i, j| nodes[i].powi(j as i32))
}

/// `A[i,j] = 1/(x[i]+y[j])`；分母不能为零或非有限数。
pub fn cauchy(x: &[f64], y: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(x)?;
    finite(y)?;
    let result = generate(x.len(), y.len(), |i, j| {
        let denominator = x[i] + y[j];
        if denominator == 0.0 || !denominator.is_finite() {
            f64::NAN
        } else {
            1.0 / denominator
        }
    })?;
    Ok(result)
}

/// `(cols+1) × cols` 的 Läuchli 矩阵 `[ones; epsilon * I]`。
pub fn lauchli(cols: usize, epsilon: f64) -> Result<TestMatrix, MatrixError> {
    finite(&[epsilon])?;
    if epsilon < 0.0 {
        return Err(MatrixError::InvalidParameter("epsilon must be nonnegative"));
    }
    let rows = cols.checked_add(1).ok_or(MatrixError::DimensionOverflow)?;
    generate(rows, cols, |i, j| {
        if i == 0 {
            1.0
        } else if i - 1 == j {
            epsilon
        } else {
            0.0
        }
    })
}

/// Kahan 上三角矩阵：对角为 sin(theta)^i，上三角为 -cos(theta)*sin(theta)^i。
pub fn kahan(n: usize, theta: f64) -> Result<TestMatrix, MatrixError> {
    if !theta.is_finite() || theta <= 0.0 || theta >= std::f64::consts::FRAC_PI_2 {
        return Err(MatrixError::InvalidParameter("theta must be in (0, pi/2)"));
    }
    if n > i32::MAX as usize {
        return Err(MatrixError::InvalidParameter("Kahan order is too large"));
    }
    let (s, c) = theta.sin_cos();
    generate(n, n, |i, j| {
        if j < i {
            0.0
        } else {
            s.powi(i as i32) * if i == j { 1.0 } else { -c }
        }
    })
}

/// LU 增长因子难例；不是用于聚集特征值的 Wilkinson 对称三对角矩阵。
pub fn wilkinson_growth(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if i == j || j + 1 == n {
            1.0
        } else if i > j {
            -1.0
        } else {
            0.0
        }
    })
}

pub fn grcar(n: usize, superdiagonals: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if j >= i && j - i <= superdiagonals {
            1.0
        } else if i > j && i - j == 1 {
            -1.0
        } else {
            0.0
        }
    })
}

pub fn jordan(n: usize, eigenvalue: f64) -> Result<TestMatrix, MatrixError> {
    finite(&[eigenvalue])?;
    generate(n, n, |i, j| {
        if i == j {
            eigenvalue
        } else if j > i && j - i == 1 {
            1.0
        } else {
            0.0
        }
    })
}

/// 首一多项式 `x^n + coefficients[n-1] x^(n-1) + ... + coefficients[0]`
/// 的伴随矩阵；次对角线为一，末列为系数的相反数。
pub fn companion(coefficients: &[f64]) -> Result<TestMatrix, MatrixError> {
    finite(coefficients)?;
    let n = coefficients.len();
    generate(n, n, |i, j| {
        if j + 1 == n {
            -coefficients[i]
        } else if i > j && i - j == 1 {
            1.0
        } else {
            0.0
        }
    })
}

// SplitMix64：显式 wrapping 运算；uniform/rademacher 的位序列不依赖外部 RNG。
fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

/// 固定种子的 [-1,1) 均匀伪随机样本。
pub fn uniform(rows: usize, cols: usize, seed: u64) -> Result<TestMatrix, MatrixError> {
    let mut state = seed;
    generate(rows, cols, |_, _| {
        (next_random(&mut state) >> 11) as f64 * (2.0 / (1u64 << 53) as f64) - 1.0
    })
}

/// 固定种子的 ±1 样本。
pub fn rademacher(rows: usize, cols: usize, seed: u64) -> Result<TestMatrix, MatrixError> {
    let mut state = seed;
    generate(rows, cols, |_, _| {
        if next_random(&mut state) & 1 == 0 {
            -1.0
        } else {
            1.0
        }
    })
}

fn thin_orthogonal(rows: usize, cols: usize, seed: u64) -> Result<TestMatrix, MatrixError> {
    let mut q = generate(rows, cols, |i, j| f64::from(i == j))?;
    if rows == 0 || cols == 0 {
        return Ok(q);
    }
    for pass in 0..4 {
        let v = uniform(rows, 1, seed.wrapping_add(pass))?;
        let norm_squared: f64 = v.data.iter().map(|x| x * x).sum();
        if norm_squared == 0.0 {
            continue;
        }
        for j in 0..cols {
            let dot: f64 = (0..rows).map(|i| v.data[i] * q.data[i * cols + j]).sum();
            for i in 0..rows {
                q.data[i * cols + j] -= 2.0 * v.data[i] * dot / norm_squared;
            }
        }
    }
    Ok(q)
}

/// 四个带种子的 Householder 反射之积；不声称服从 Haar 分布。
pub fn orthogonal(n: usize, seed: u64) -> Result<TestMatrix, MatrixError> {
    thin_orthogonal(n, n, seed)
}

/// 在精确算术下具有给定非负奇异值，其余奇异值为零。
/// 使用薄正交基，避免为高瘦矩阵创建 rows×rows 的完整 Q。
pub fn with_singular_values(
    rows: usize,
    cols: usize,
    values: &[f64],
    seed: u64,
) -> Result<TestMatrix, MatrixError> {
    finite(values)?;
    if values.len() > rows.min(cols) || values.iter().any(|&x| x < 0.0) {
        return Err(MatrixError::InvalidParameter(
            "invalid singular value count or sign",
        ));
    }
    let u = thin_orthogonal(rows, values.len(), seed)?;
    let v = thin_orthogonal(cols, values.len(), seed ^ 0xd1b54a32d192ed03)?;
    generate(rows, cols, |i, j| {
        (0..values.len())
            .map(|p| u.data[i * values.len() + p] * values[p] * v.data[j * values.len() + p])
            .sum()
    })
}

/// 对称矩阵，给定值为精确算术下的目标特征值。正值/零值/异号值分别
/// 用于正定、半正定和不定测试；浮点舍入后需自行检查实际性质。
pub fn with_eigenvalues(values: &[f64], seed: u64) -> Result<TestMatrix, MatrixError> {
    finite(values)?;
    let q = orthogonal(values.len(), seed)?;
    generate(values.len(), values.len(), |i, j| {
        let (a, b) = if i <= j { (i, j) } else { (j, i) };
        (0..values.len())
            .map(|p| q.data[a * values.len() + p] * values[p] * q.data[b * values.len() + p])
            .sum()
    })
}

/// Dirichlet 边界下的一维二阶差分矩阵，主对角为 2。
pub fn poisson_1d(n: usize) -> Result<TestMatrix, MatrixError> {
    tridiagonal(n, -1.0, 2.0, -1.0)
}

/// side×side 网格上的 Dirichlet 五点差分；稠密测试表示，主对角为 4。
pub fn poisson_2d(side: usize) -> Result<TestMatrix, MatrixError> {
    let n = side
        .checked_mul(side)
        .ok_or(MatrixError::DimensionOverflow)?;
    generate(n, n, |i, j| {
        if i == j {
            4.0
        } else {
            let distance = (i / side).abs_diff(j / side) + (i % side).abs_diff(j % side);
            if distance == 1 { -1.0 } else { 0.0 }
        }
    })
}

/// side³ 网格上的 Dirichlet 七点差分；稠密测试表示，主对角为 6。
pub fn poisson_3d(side: usize) -> Result<TestMatrix, MatrixError> {
    let plane = side
        .checked_mul(side)
        .ok_or(MatrixError::DimensionOverflow)?;
    let n = plane
        .checked_mul(side)
        .ok_or(MatrixError::DimensionOverflow)?;
    generate(n, n, |i, j| {
        if i == j {
            6.0
        } else {
            let distance = (i / plane).abs_diff(j / plane)
                + ((i / side) % side).abs_diff((j / side) % side)
                + (i % side).abs_diff(j % side);
            if distance == 1 { -1.0 } else { 0.0 }
        }
    })
}

/// 无自环、正权无向图的 L=D-W；平行边按权重相加，孤立点保留。
pub fn graph_laplacian(
    vertices: usize,
    edges: &[(usize, usize, f64)],
) -> Result<TestMatrix, MatrixError> {
    for &(u, v, weight) in edges {
        if u >= vertices || v >= vertices || u == v || !weight.is_finite() || weight <= 0.0 {
            return Err(MatrixError::InvalidParameter(
                "invalid undirected positive-weight edge",
            ));
        }
    }
    let mut result = zeros(vertices, vertices)?;
    for &(u, v, weight) in edges {
        result.data[u * vertices + u] += weight;
        result.data[v * vertices + v] += weight;
        result.data[u * vertices + v] -= weight;
        result.data[v * vertices + u] -= weight;
    }
    finite(&result.data)?;
    Ok(result)
}

pub fn path_laplacian(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if i == j {
            f64::from(i > 0) + f64::from(i + 1 < n)
        } else if i.abs_diff(j) == 1 {
            -1.0
        } else {
            0.0
        }
    })
}

/// 简单环图要求 n≥3。
pub fn cycle_laplacian(n: usize) -> Result<TestMatrix, MatrixError> {
    if n < 3 {
        return Err(MatrixError::InvalidParameter(
            "a simple cycle needs at least 3 vertices",
        ));
    }
    generate(n, n, |i, j| {
        if i == j {
            2.0
        } else if i.abs_diff(j) == 1 || i.abs_diff(j) == n - 1 {
            -1.0
        } else {
            0.0
        }
    })
}

pub fn star_laplacian(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| {
        if i == j {
            if i == 0 { (n - 1) as f64 } else { 1.0 }
        } else if i == 0 || j == 0 {
            -1.0
        } else {
            0.0
        }
    })
}

pub fn complete_laplacian(n: usize) -> Result<TestMatrix, MatrixError> {
    generate(n, n, |i, j| if i == j { (n - 1) as f64 } else { -1.0 })
}

/// 二维网格的组合拉普拉斯，边界度数降低；与 Dirichlet Poisson 矩阵不同。
pub fn grid_laplacian(rows: usize, cols: usize) -> Result<TestMatrix, MatrixError> {
    let n = rows
        .checked_mul(cols)
        .ok_or(MatrixError::DimensionOverflow)?;
    generate(n, n, |i, j| {
        let (r, c) = (i / cols, i % cols);
        if i == j {
            f64::from(r > 0) + f64::from(r + 1 < rows) + f64::from(c > 0) + f64::from(c + 1 < cols)
        } else if r.abs_diff(j / cols) + c.abs_diff(j % cols) == 1 {
            -1.0
        } else {
            0.0
        }
    })
}

/// 两个等大完全图由一条正权边连接；bridge_weight 很小时形成弱桥难例。
pub fn barbell_laplacian(
    clique_size: usize,
    bridge_weight: f64,
) -> Result<TestMatrix, MatrixError> {
    if clique_size == 0 || !bridge_weight.is_finite() || bridge_weight <= 0.0 {
        return Err(MatrixError::InvalidParameter(
            "invalid barbell size or bridge weight",
        ));
    }
    let n = clique_size
        .checked_mul(2)
        .ok_or(MatrixError::DimensionOverflow)?;
    generate(n, n, |i, j| {
        let bridge_i = i == clique_size - 1 || i == clique_size;
        if i == j {
            (clique_size - 1) as f64 + if bridge_i { bridge_weight } else { 0.0 }
        } else if i / clique_size == j / clique_size {
            -1.0
        } else if bridge_i && (j == clique_size - 1 || j == clique_size) {
            -bridge_weight
        } else {
            0.0
        }
    })
}

/// 不依赖随机数的 18 个小型固定样例，包含空维度、选主元、秩亏及长方阵。
pub fn small_cases() -> Result<Vec<(&'static str, TestMatrix)>, MatrixError> {
    [
        ("empty_0x0", 0, 0, vec![]),
        ("empty_0x3", 0, 3, vec![]),
        ("empty_3x0", 3, 0, vec![]),
        ("scalar_negative", 1, 1, vec![-3.0]),
        ("zero_2x3", 2, 3, vec![0.0; 6]),
        ("identity_2", 2, 2, vec![1.0, 0.0, 0.0, 1.0]),
        ("pivot_required", 2, 2, vec![0.0, 1.0, 1.0, 1.0]),
        ("singular", 2, 2, vec![1.0, 2.0, 2.0, 4.0]),
        ("nearly_singular", 2, 2, vec![1.0, 1.0, 1.0, 1.0 + 1e-8]),
        ("spd", 2, 2, vec![4.0, 1.0, 1.0, 3.0]),
        ("indefinite", 2, 2, vec![0.0, 1.0, 1.0, 0.0]),
        ("upper", 2, 2, vec![2.0, 3.0, 0.0, -1.0]),
        ("lower", 2, 2, vec![2.0, 0.0, 3.0, -1.0]),
        ("rank_one", 3, 2, vec![1.0, 2.0, 2.0, 4.0, 3.0, 6.0]),
        ("tall", 4, 2, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]),
        (
            "wide",
            2,
            4,
            vec![1.0, -2.0, 3.0, -4.0, 5.0, 6.0, -7.0, 8.0],
        ),
        (
            "nonnormal",
            3,
            3,
            vec![1.0, 100.0, 0.0, 0.0, 1.0, 100.0, 0.0, 0.0, 1.0],
        ),
        (
            "zero_row_column",
            3,
            3,
            vec![1.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 4.0],
        ),
    ]
    .into_iter()
    .map(|(name, rows, cols, data)| Ok((name, TestMatrix::from_vec(rows, cols, data)?)))
    .collect()
}

/// 40 个具名参数化样例，n≥3。适用于小/中规模验证，会同时保存所有样例。
/// seed 显式决定随机样本和反射；浮点超越函数不保证跨平台逐位相同。
pub fn standard_cases(n: usize, seed: u64) -> Result<Vec<(&'static str, TestMatrix)>, MatrixError> {
    if n < 3 {
        return Err(MatrixError::InvalidParameter("standard cases need n >= 3"));
    }
    // 在构造辅助向量之前检查主要的 n×n 形状。
    n.checked_mul(n).ok_or(MatrixError::DimensionOverflow)?;
    let diag: Vec<_> = (0..n)
        .map(|i| if i % 2 == 0 { 1.0 } else { -2.0 })
        .collect();
    let nodes: Vec<_> = (0..n)
        .map(|i| -1.0 + 2.0 * i as f64 / (n - 1) as f64)
        .collect();
    let positive: Vec<_> = (0..n).map(|i| 1.0 + i as f64 / n as f64).collect();
    let decay: Vec<_> = (0..n)
        .map(|i| 10f64.powf(-6.0 * i as f64 / (n - 1) as f64))
        .collect();
    let low_rank = &positive[..n / 2];
    let semidefinite: Vec<_> = (0..n).map(|i| if i < n / 2 { 1.0 } else { 0.0 }).collect();
    let side = n.isqrt();
    Ok(vec![
        ("zero", zeros(n, n)?),
        ("ones", constant(n, n, 1.0)?),
        ("identity", identity(n)?),
        ("signed_diagonal", diagonal(&diag)?),
        (
            "permutation",
            permutation(&(0..n).map(|i| (i + 1) % n).collect::<Vec<_>>())?,
        ),
        ("upper_triangular", triangular(n, true)?),
        ("lower_triangular", triangular(n, false)?),
        ("bidiagonal", tridiagonal(n, 0.0, 2.0, -1.0)?),
        ("tridiagonal", tridiagonal(n, -2.0, 4.0, 1.0)?),
        ("toeplitz", toeplitz(&positive, &positive)?),
        (
            "hankel",
            hankel(
                n,
                n,
                &(0..2 * n - 1).map(|i| i as f64 + 1.0).collect::<Vec<_>>(),
            )?,
        ),
        ("circulant", circulant(&positive)?),
        ("arrowhead", arrowhead(&positive, &vec![0.25; n - 1])?),
        (
            "block_diagonal",
            block_diagonal(&[identity(n / 2)?, diagonal(&diag[n / 2..])?])?,
        ),
        ("kronecker", kronecker(&identity(2)?, &poisson_1d(n / 2)?)?),
        ("hilbert", hilbert(n)?),
        ("lotkin", lotkin(n)?),
        ("vandermonde", vandermonde(&nodes, n)?),
        ("cauchy", cauchy(&positive, &positive)?),
        ("lauchli", lauchli(n, 1e-8)?),
        ("kahan", kahan(n, 0.4)?),
        ("wilkinson_growth", wilkinson_growth(n)?),
        ("grcar", grcar(n, 3)?),
        ("jordan", jordan(n, 1.0)?),
        ("companion", companion(&diag)?),
        ("uniform", uniform(n, n, seed)?),
        ("rademacher", rademacher(n, n, seed)?),
        ("orthogonal", orthogonal(n, seed)?),
        ("spd_spectrum", with_eigenvalues(&positive, seed)?),
        ("indefinite_spectrum", with_eigenvalues(&diag, seed)?),
        (
            "semidefinite_spectrum",
            with_eigenvalues(&semidefinite, seed)?,
        ),
        ("low_rank", with_singular_values(n + 1, n, low_rank, seed)?),
        (
            "decaying_spectrum",
            with_singular_values(n, n, &decay, seed)?,
        ),
        ("poisson_1d", poisson_1d(n)?),
        ("poisson_2d", poisson_2d(side)?),
        ("path_laplacian", path_laplacian(n)?),
        ("cycle_laplacian", cycle_laplacian(n)?),
        ("star_laplacian", star_laplacian(n)?),
        ("grid_laplacian", grid_laplacian(side, side)?),
        ("barbell_laplacian", barbell_laplacian(n / 2, 1e-6)?),
    ])
}

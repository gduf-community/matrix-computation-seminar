# 矩阵测试库与 CI

`test_matrices` 提供连续行主序的 `f64` 测试数据，使用单个 `TestMatrix` 保存形状和数据。它服务于算法验证和实验，不是生产矩阵容器。当前包含 18 个固定小样例、40 组参数化样例，以及可单独调用的生成器。

## 使用

```rust
use matrix_algorithms::{dense::matmul, test_matrices};

let a = test_matrices::hilbert(8)?;
let b = test_matrices::identity(8)?;
let mut c = vec![0.0; 64];
matmul(a.as_slice(), b.as_slice(), &mut c, a.rows(), a.cols(), b.cols())?;
assert_eq!(a.as_slice(), c);
# Ok::<(), Box<dyn std::error::Error>>(())
```

输出可检查的 CSV 目录：

```sh
cargo run --locked --example matrix_catalogue -- 8 42
```

两个参数依次为阶数（至少 3）和 u64 种子。默认 8、42；输出 58 行样例及表头，包含名称、实际行列数、极值和 Frobenius 范数。部分样例为长方阵或网格，实际维度以输出为准。

## 已有矩阵

| 分组 | 生成器或具名样例 |
| --- | --- |
| 基础 | zero、ones、identity、signed_diagonal、permutation，上/下三角、双/三对角 |
| 结构 | Toeplitz、Hankel、circulant、arrowhead、block_diagonal、Kronecker |
| 数值难例 | Hilbert、Lotkin、Vandermonde、Cauchy、Läuchli、Kahan、Wilkinson LU 增长因子矩阵 |
| 谱难例 | Grcar、Jordan、首一多项式 companion |
| 种子控制 | uniform、Rademacher、四次 Householder 反射构造的 orthogonal |
| 目标谱 | with_eigenvalues：正定、半正定、不定；with_singular_values：矩形低秩、衰减谱 |
| 差分 | 一维、二维、三维 Dirichlet Poisson；三维生成器单独调用，不在 40 组标准样例中 |
| 图 | 自定义正权无向图、path、cycle、star、complete、grid、弱桥 barbell；自定义图保留孤立点和非连通分量 |

固定小样例额外覆盖 0×0、0×3、3×0、负标量、必须换主元的矩阵、奇异和近奇异矩阵、正定/不定矩阵、零行零列、秩一和高瘦/矮胖矩阵。`from_vec` 可显式装入 NaN、无穷大、正负零及次正规数；具名生成器要求有限参数和有限输出。

矩阵公式、排列方向、幂次顺序及各自参数约束以 rustdoc 为准。例如 Cauchy 使用 `1/(x[i]+y[j])`；Vandermonde 使用升幂；companion 的次对角线为一、末列为首一多项式系数的相反数。

## 性质和验证方式

- 测试矩阵的尺寸经过溢出与数据长度检查，生成存储使用 fallible reservation；空矩阵不会遍历形状很大但元素数为零的维度。
- SplitMix64 明确使用 wrapping 运算，uniform 和 Rademacher 的固定种子序列可重复。正交基采用四个反射之积，不声称是 Haar 分布。涉及 sin、cos、powf 或浮点约简的结果不承诺跨平台逐位一致。
- `with_singular_values` 使用薄正交基构造 `U diag(sigma) V^T`；`with_eigenvalues` 构造 `Q diag(lambda) Q^T` 并显式保持对称。秩、条件数和正定性是精确算术下的目标；极小奇异值、极端尺度和舍入可能改变实际数值性质。
- 所有图和 Poisson 生成器当前都返回稠密测试表示。Poisson 的 Dirichlet 主对角为 2/4/6；组合图拉普拉斯的主对角为实际加权度数。后者保留零空间，不能直接当作正定矩阵使用。
- `standard_cases` 同时保留 40 个矩阵，适合小/中规模语料。大规模实验单独调用所需生成器并按元素数量预算内存；当前没有稀疏存储或惰性算子接口。

测试包含手写数组、已知 Hilbert 逆矩阵、Läuchli Gram 矩阵、Wilkinson 消元增长、正交性、给定谱的小阶幂迹、图能量恒等式、Poisson 解析模态和边界条件。谱测试没有把另一份相同的反射实现当作参考答案。

现有 GEMM 对全部小样例和标准样例执行列缩放、列置换校验；尺寸边界另外使用 i128 精确累加核验整数乘积，普通浮点乘积按逐元素绝对乘积和设置舍入误差界。测试通过支持已覆盖的输入，不是一般稳定性证明。

## CI 分层

| 层级 | 触发 | 内容 |
| --- | --- | --- |
| 快速 | 每次 push、PR、手动运行；Windows/Linux | 格式、Clippy、普通测试与 doctest、文档、资料同步、两个示例、基准入口 |
| release 扩展 | 同上；Linux | 优化构建普通测试；40 组×9 个阶数×3 个种子，共 1080 个样例，每个验证列缩放和置换；上传日志、CSV 目录与编译器版本 |
| stress | 手动 workflow_dispatch，勾选 stress | 阶数 257/513 的 80 个样例，以及 4097×17 的低秩样例；单独限制运行时间 |

扩展阶数为 31/32/33、63/64/65、127/128/129。普通 `cargo test` 显式忽略两个较大语料测试，CI 使用名称过滤执行相应层级，避免把 debug stress 混入快速检查。

```sh
cargo test --locked
cargo test --locked --release
cargo test --locked --release --test matrix_corpus extended_corpus -- --ignored --nocapture
cargo test --locked --release --test matrix_corpus stress_corpus -- --ignored --nocapture
```

共享 runner 只判断正确性与入口能否运行，不设 GFLOP/s 或运行时间回归阈值。真实性能实验继续遵循 [性能验证约定](benchmarking.md)。

## 后续覆盖

当前实现集中于可生成的实数测试矩阵。CSR/CSC、Matrix Market 与真实外部样本、复数、f32/混合精度、有限域、矩阵视图/步长和 Q/K/V 分页注意力案例，在对应算法进入实现时补充；当前没有这些能力的占位后端或完成声明。

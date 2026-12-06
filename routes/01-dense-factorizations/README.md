# 01 · LU、QR 与 Cholesky：正确性、稳定性和混合精度

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

建立分解算法的正确性、浮点误差与迭代改进依据，逐步实现稠密线性系统求解。

## 阶段任务

- [ ] 推导带部分选主元 LU、Householder QR、Cholesky 的不变量、适用条件与误差模型。
- [ ] 实现 Rust 参考分解和三角求解，覆盖奇异、非正定、长方阵及病态输入。
- [ ] 研究分块与混合精度迭代改进，比较残差、重构误差、迭代次数和运行成本。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：LU / QR / Cholesky、三角求解与迭代改进。当前尚无实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B01 · Computational Linear Algebra

- 类型：开放课程讲义；年份：Edition 2026.0 (2026-11-26)。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Colin J. Cotter; Anna Broms (2026 revision); Imperial College London。
- 链接：[来源](<https://comp-lin-alg.github.io/>) · [PDF](<https://comp-lin-alg.github.io/Computationallinearalgebracourse.pdf>)
- 本地文件名：`materials/B01_Computational_Linear_Algebra.pdf`
- 阅读定位 / 备注：QR、LU、算法分析、稳定性与特征问题；第 2 讲的 SVD 与低秩近似另配 S01 和原论文。

### S01 · Fundamentals of Numerical Computation

- 类型：在线教材；年份：在线版；访问于 2026-12-06。
- 阅读要求：专题补充；获取方式：仅保存链接。
- 作者：Tobin A. Driscoll; Richard J. Braun。
- 链接：[来源](<https://fncbook.com/>)
- 阅读定位 / 备注：保存在线章节入口，不下载站点。第 1 讲读 [LU](https://fncbook.com/python/lu/)、[Cholesky 与矩阵结构](https://fncbook.com/python/structure/)、[QR](https://fncbook.com/python/qr/)、[条件性](https://fncbook.com/python/conditioning/)、[稳定性](https://fncbook.com/python/stability/)；第 2 讲读 [SVD](https://fncbook.com/python/svd/)。Python 示例用于理解算法，项目最终实现仍为 Rust。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Accelerating the Solution of Linear Systems by Iterative Refinement in Three Precisions

- 类型：论文 奠基/关键方法；年份：2018。
- 作者：Erin Carson; Nicholas J. Higham。
- 链接：[来源](<https://eprints.maths.manchester.ac.uk/2629/>) · [PDF](<https://eprints.maths.manchester.ac.uk/2629/1/cahi18.pdf>)
- 本地文件名：`materials/01_2018_Accelerating_the_Solution_of_Linear_Systems_by_Iterative_Refinement_in.pdf`

### HPL-MxP Benchmark: Mixed-Precision Algorithms, Iterative Refinement, and Scalable Data Generation

- 类型：论文 近期系统/基准；年份：2025。
- 作者：Jack Dongarra; Piotr Luszczek。
- 链接：[来源](<https://arxiv.org/abs/2509.19618>) · [PDF](<https://arxiv.org/pdf/2509.19618>)
- 本地文件名：`materials/02_2025_HPL_MxP_Benchmark_Mixed_Precision_Algorithms_Iterative_Refinement_and_.pdf`

### Numerical Linear Algebra

- 类型：经典著作（延伸参考，无需下载）；年份：25th Anniversary Edition / 1997 original。
- 作者：Lloyd N. Trefethen; David Bau III。
- 链接：[来源](<https://epubs.siam.org/doi/10.1137/1.9781611977165>)
- 阅读定位 / 备注：Lectures 7–10（QR）、20–23（LU / Cholesky）；另参考稳定性 Lecture 12–19

### Reference-LAPACK/lapack

- 类型：源码。
- 链接：[来源](<https://github.com/Reference-LAPACK/lapack>)
- 阅读定位 / 备注：SRC/dgetrf.f、SRC/dgeqrf.f、SRC/dpotrf.f；按例程名检索调用关系

<!-- original-references:end -->

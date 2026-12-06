# 02 · SVD、特征值与随机化低秩近似

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

连接谱分解、低秩近似的数学保证与可验证的随机算法实现。

## 阶段任务

- [ ] 明确对称与非对称特征问题、SVD 和低秩近似的不同契约及误差指标。
- [ ] 实现小规模确定性参考算法与随机 range finder，记录分布假设和随机种子。
- [ ] 研究随机 SVD、幂迭代与 block 方法，用重构误差、正交性和谱残差比较质量与速度。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：谱算法与随机低秩近似。当前尚无实现。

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

### Finding Structure with Randomness: Probabilistic Algorithms for Constructing Approximate Matrix Decompositions

- 类型：论文 随机 SVD 奠基综述；年份：2011。
- 作者：Nathan Halko; Per-Gunnar Martinsson; Joel A. Tropp。
- 链接：[来源](<https://arxiv.org/abs/0909.4061>) · [PDF](<https://arxiv.org/pdf/0909.4061>)
- 本地文件名：`materials/01_2011_Finding_Structure_with_Randomness_Probabilistic_Algorithms_for_Constru.pdf`

### Fast and Accurate Randomized Algorithms for Linear Systems and Eigenvalue Problems

- 类型：论文 随机化特征值方法；年份：2024。
- 作者：Yuji Nakatsukasa; Joel A. Tropp。
- 链接：[来源](<https://people.maths.ox.ac.uk/nakatsukasa/research.htm>) · [PDF](<https://tropp.caltech.edu/papers/NT24-Fast-Accurate-SIMAX.pdf>)
- 本地文件名：`materials/02_2024_Fast_and_Accurate_Randomized_Algorithms_for_Linear_Systems_and_Eigenva.pdf`

### Row-aware Randomized SVD with Applications

- 类型：论文 近期 SVD / 2024 预印本；年份：2026。
- 作者：Davide Palitta; Sascha Portaro。
- 链接：[来源](<https://arxiv.org/abs/2408.04503>) · [PDF](<https://arxiv.org/pdf/2408.04503>)
- 本地文件名：`materials/03_2026_Row_aware_Randomized_SVD_with_Applications.pdf`
- 阅读定位 / 备注：arXiv 首发于 2024 年；期刊论文 2026 年发表。

### Numerical Linear Algebra

- 类型：经典著作（延伸参考，无需下载）；年份：25th Anniversary Edition / 1997 original。
- 作者：Lloyd N. Trefethen; David Bau III。
- 链接：[来源](<https://epubs.siam.org/doi/10.1137/1.9781611977165>)
- 阅读定位 / 备注：Lectures 4–5（SVD）、24–31（特征值及相关数值算法）

### Reference-LAPACK/lapack

- 类型：源码。
- 链接：[来源](<https://github.com/Reference-LAPACK/lapack>)
- 阅读定位 / 备注：SRC/dgesvd.f、SRC/dsyevr.f、SRC/dgeev.f；比较问题设定与例程选择

<!-- original-references:end -->

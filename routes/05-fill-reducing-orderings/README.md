# 05 · 消元图、Fill-in 与填充优化排序

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

把消元过程与图结构对应起来，研究排序对稀疏分解存储与运算量的影响。

## 阶段任务

- [ ] 推导消元图、消元树与填充模式；用小型图核验符号消元。
- [ ] 实现自然顺序、基础最小度排序与置换检查，再研究 AMD。
- [ ] 比较排序成本、填充数与后续分解成本，研究动态稀疏模式下的排序复用。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：符号消元、消元树及填充优化排序，与路线 04 共享稀疏结构。当前尚无实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B03 · Algorithms for Sparse Linear Systems

- 类型：开放教材；年份：2023。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Jennifer Scott; Miroslav Tůma。
- 链接：[来源](<https://link.springer.com/book/10.1007/978-3-031-25820-6>) · [PDF](<https://oer.usk.ac.id/files/original/d23aed8a00c715e3b9a396cbe162ae74.pdf>)
- 本地文件名：`materials/B03_Algorithms_for_Sparse_Linear_Systems.pdf`
- 阅读定位 / 备注：稀疏存储与图、Cholesky 符号/数值阶段、稀疏 LU 及重排序；按原书目录定位各讲阅读范围。出版社提供整本开放获取 PDF。 Springer 直链返回 Client Challenge，改从 USK 大学开放教材库下载同 ISBN 全文：https://oer.usk.ac.id/items/show/7560 。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### An Approximate Minimum Degree Ordering Algorithm

- 类型：论文 AMD 奠基；年份：1996。
- 作者：Patrick R. Amestoy; Timothy A. Davis; Iain S. Duff。
- 链接：[来源](<https://doi.org/10.1137/S0895479894278952>) · [PDF](<https://people.engr.tamu.edu/davis/publications_files/An_Approximate_Minimum_Degree_Ordering_Algorithm.pdf>)
- 本地文件名：`materials/01_1996_An_Approximate_Minimum_Degree_Ordering_Algorithm.pdf`

### Adaptive Algebraic Reuse of Reordering in Cholesky Factorization with Dynamic Sparsity Pattern

- 类型：论文 近期动态排序（Parth）；年份：2025。
- 作者：Behrooz Zarebavani; Danny M. Kaufman; David I. W. Levin; Maryam Mehri Dehnavi。
- 链接：[来源](<https://arxiv.org/abs/2501.04011>) · [PDF](<https://arxiv.org/pdf/2501.04011>)
- 本地文件名：`materials/02_2025_Adaptive_Algebraic_Reuse_of_Reordering_in_Cholesky_Factorization_with_.pdf`
- 阅读定位 / 备注：预印本题目用单数，2025 TOG 正式标题略有变化。

### Direct Methods for Sparse Linear Systems

- 类型：经典著作（延伸参考，无需下载）；年份：2006。
- 作者：Timothy A. Davis。
- 链接：[来源](<https://epubs.siam.org/doi/10.1137/1.9780898718881>)
- 阅读定位 / 备注：Chapter 7: Fill-reducing orderings；Chapter 4: Cholesky factorization

### DrTimothyAldenDavis/SuiteSparse

- 类型：源码。
- 链接：[来源](<https://github.com/DrTimothyAldenDavis/SuiteSparse>)
- 阅读定位 / 备注：AMD/Source、CHOLMOD；检索 elimination tree、ordering、analyze

<!-- original-references:end -->

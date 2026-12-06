# 10 · 有限域矩阵计算：精确算术、分块与并行消元

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

在精确算术契约下实现有限域矩阵运算，再研究分块和并行消元。

## 阶段任务

- [ ] 明确有限域表示与模数条件、溢出界、约简策略及可逆元要求。
- [ ] 实现素域参考运算和高斯消元，使用域内等式核验秩、行列式和线性系统解。
- [ ] 研究延迟约简、分块 GEMM 与并行消元，显式验证中间值范围及不同模数的正确性。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：有限域标量与矩阵运算、精确消元和分块优化。当前尚无实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B06 · A Computational Introduction to Number Theory and Algebra (Version 2)

- 类型：开放教材；年份：2008 (Version 2)。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Victor Shoup。
- 链接：[来源](<https://www.shoup.net/ntb/>) · [PDF](<https://www.shoup.net/ntb/ntb-v2.pdf>)
- 本地文件名：`materials/B06_Computational_Number_Theory_and_Algebra_v2.pdf`
- 阅读定位 / 备注：第 14 章有限域上的高斯消元，第 18 章线性递推与稀疏线性系统，第 19 章有限域。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Dense Linear Algebra over Finite Fields: The FFLAS and FFPACK Packages

- 类型：论文 FFLAS/FFPACK 奠基；年份：2008。
- 作者：Jean-Guillaume Dumas; Pascal Giorgi; Clément Pernet。
- 链接：[来源](<https://arxiv.org/abs/cs/0601133>) · [PDF](<https://arxiv.org/pdf/cs/0601133>)
- 本地文件名：`materials/01_2008_Dense_Linear_Algebra_over_Finite_Fields_The_FFLAS_and_FFPACK_Packages.pdf`
- 阅读定位 / 备注：预印本 2006，TOMS 2008。

### A Parallel Algorithm for Gaussian Elimination over Finite Fields

- 类型：论文 近期并行精确消元；年份：2026。
- 作者：Stephen Linton; Gabriele Nebe; Alice C. Niemeyer; Richard Parker; Jon Thackray。
- 链接：[来源](<https://arxiv.org/abs/1806.04211>) · [PDF](<https://arxiv.org/pdf/1806.04211>)
- 本地文件名：`materials/02_2026_A_Parallel_Algorithm_for_Gaussian_Elimination_over_Finite_Fields.pdf`
- 阅读定位 / 备注：arXiv 首发 2018，经扩展、修改后期刊 2026；不是 2026 新首发预印本。

### Computing Krylov Iterates in the Time of Matrix Multiplication

- 类型：论文 精确 Krylov 进阶；年份：2024。
- 作者：Vincent Neiger; Clément Pernet; Gilles Villard。
- 链接：[来源](<https://arxiv.org/abs/2402.07345>) · [PDF](<https://arxiv.org/pdf/2402.07345>)
- 本地文件名：`materials/03_2024_Computing_Krylov_Iterates_in_the_Time_of_Matrix_Multiplication.pdf`

### Modern Computer Algebra

- 类型：经典著作（延伸参考，无需下载）；年份：3rd edition (2013)。
- 作者：Joachim von zur Gathen; Jürgen Gerhard。
- 链接：[来源](<https://www.cambridge.org/core/books/modern-computer-algebra/DB3563D4013401734851CF683D2F03F0>)
- 阅读定位 / 备注：Part III Gauß（线性代数 / 矩阵算法）、与 modular algorithms 相关的部分；按出版社 3rd ed. 目录定位

### linbox-team/fflas-ffpack

- 类型：源码。
- 链接：[来源](<https://github.com/linbox-team/fflas-ffpack>)
- 阅读定位 / 备注：fflas/、ffpack/；重点 FFLAS GEMM、LQUP、rank/determinant

<!-- original-references:end -->

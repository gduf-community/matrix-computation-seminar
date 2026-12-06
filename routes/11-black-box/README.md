# 11 · 黑盒矩阵算法：Wiedemann、Block Wiedemann、LinBox

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

仅通过矩阵向量或矩阵块乘法研究有限域线性系统与最小多项式计算。

## 阶段任务

- [ ] 明确黑盒算子、Krylov 序列、最小多项式及随机投影的假设与失败事件。
- [ ] 在路线 10 的精确算术上复现标量 Wiedemann，并用小规模显式矩阵独立核验。
- [ ] 研究 Block Wiedemann、稀疏块乘与重试策略，记录种子、证书、失败率和成本。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：黑盒算子接口与 Wiedemann 系列算法；接口在实际实现时确定。当前尚无实现。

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

### P02 · Fast Computation of Linear Generators for Matrix Sequences and Application to the Block Wiedemann Algorithm

- 类型：论文 补充研究；年份：2001。
- 阅读要求：补充研究；获取方式：下载PDF。
- 作者：Emmanuel Thomé。
- 链接：[来源](<https://members.loria.fr/EThome/>) · [PDF](<https://members.loria.fr/EThome/files/fastbw.pdf>)
- 本地文件名：`materials/P02_Thome_Fast_Block_Wiedemann_2001.pdf`
- 阅读定位 / 备注：矩阵序列线性生成器与 Block Wiedemann 的计算优化；不替代 Coppersmith (1994) 的历史与算法基础，保留原始 DOI 和 HTTP 403 记录。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Solving Sparse Linear Equations over Finite Fields

- 类型：论文 Wiedemann 奠基；年份：1986。
- 作者：Douglas H. Wiedemann。
- 链接：[来源](<https://doi.org/10.1109/TIT.1986.1057137>) · [PDF](<https://www.enseignement.polytechnique.fr/informatique/profs/Francois.Morain/Master1/Crypto/projects/Wiedemann86.pdf>)
- 本地文件名：`materials/01_1986_Solving_Sparse_Linear_Equations_over_Finite_Fields.pdf`

### Solving Homogeneous Linear Equations over GF(2) via Block Wiedemann Algorithm

- 类型：论文 Block Wiedemann 奠基；年份：1994。
- 作者：Don Coppersmith。
- 链接：[来源](<https://doi.org/10.1090/S0025-5718-1994-1192970-7>) · [PDF](<https://www.ams.org/journals/mcom/1994-62-205/S0025-5718-1994-1192970-7/S0025-5718-1994-1192970-7.pdf>)
- 本地文件名：`materials/02_1994_Solving_Homogeneous_Linear_Equations_over_GF_2_via_Block_Wiedemann_Alg.pdf`

### Elements of Design for Containers and Solutions in the LinBox Library

- 类型：论文 软件设计/研究实现；年份：2014。
- 作者：Brice Boyer; Jean-Guillaume Dumas; Pascal Giorgi; Clément Pernet; B. David Saunders。
- 链接：[来源](<https://arxiv.org/abs/1407.3262>) · [PDF](<https://arxiv.org/pdf/1407.3262>)
- 本地文件名：`materials/03_2014_Elements_of_Design_for_Containers_and_Solutions_in_the_LinBox_Library.pdf`

### Modern Computer Algebra

- 类型：经典著作（延伸参考，无需下载）；年份：3rd edition (2013)。
- 作者：Joachim von zur Gathen; Jürgen Gerhard。
- 链接：[来源](<https://www.cambridge.org/core/books/modern-computer-algebra/DB3563D4013401734851CF683D2F03F0>)
- 阅读定位 / 备注：Part III Gauß；重点最小多项式、Krylov 与有限域线性代数关联章节

### linbox-team/linbox

- 类型：源码。
- 链接：[来源](<https://github.com/linbox-team/linbox>)
- 阅读定位 / 备注：linbox/algorithms；检索 wiedemann、block-wiedemann、blackbox、minpoly

<!-- original-references:end -->

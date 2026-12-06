# 06 · 谱稀疏化、有效电阻与图拉普拉斯求解

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

从图能量与有效电阻建立拉普拉斯求解和谱稀疏化的理论与计算联系。

## 阶段任务

- [ ] 写清图权、连通性、零空间、右端相容性及定标方式，推导能量范数与有效电阻。
- [ ] 实现小规模受约束拉普拉斯求解和有效电阻参考计算，再研究预条件迭代。
- [ ] 研究近似消元与谱稀疏化，区分概率保证与数值证据，测量能量误差和求解复杂度。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：图拉普拉斯算子、受约束求解、预条件器和稀疏化原型。当前尚无实现。

本地已补充 Chung 作者公开的修订版前四章与参考文献；原始 `cbms.pdf` 只有 25 页，不是完整专著。具体文件和来源见 [资料下载报告](../../docs/resource-downloads.md)。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B04 · Spectral and Algebraic Graph Theory

- 类型：开放教材 / 未完成草稿；年份：草稿；本地版本见下载记录。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Daniel A. Spielman。
- 链接：[来源](<https://www.cs.yale.edu/homes/spielman/sagt/>) · [PDF](<https://www.cs.yale.edu/homes/spielman/sagt/sagt.pdf>)
- 本地文件名：`materials/B04_Spectral_and_Algebraic_Graph_Theory.pdf`
- 阅读定位 / 备注：有效电阻、图拉普拉斯、谱稀疏化与求解器。作者未完成草稿，引用具体版本和定理时核对原文；保留 Chung 的既有公开节选和修订章节。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Graph Sparsification by Effective Resistances

- 类型：论文 谱稀疏化奠基；年份：2011。
- 作者：Daniel A. Spielman; Nikhil Srivastava。
- 链接：[来源](<https://arxiv.org/abs/0803.0929>) · [PDF](<https://arxiv.org/pdf/0803.0929>)
- 本地文件名：`materials/01_2011_Graph_Sparsification_by_Effective_Resistances.pdf`
- 阅读定位 / 备注：预印本 2008；SIAM J. Comput. 2011。

### Robust and Practical Solution of Laplacian Equations by Approximate Elimination

- 类型：论文 近期算法与软件；年份：2023。
- 作者：Yuan Gao; Rasmus Kyng; Daniel A. Spielman。
- 链接：[来源](<https://arxiv.org/abs/2303.00709>) · [PDF](<https://arxiv.org/pdf/2303.00709>)
- 本地文件名：`materials/02_2023_Robust_and_Practical_Solution_of_Laplacian_Equations_by_Approximate_El.pdf`

### Spectral Graph Theory

- 类型：经典著作（延伸参考，无需下载）；年份：CBMS 92 (1997)。
- 作者：Fan R. K. Chung。
- 链接：[来源](<https://doi.org/10.1090/cbms/092>) · [PDF](<https://fanchung.ucsd.edu/research/cbms.pdf>)
- 阅读定位 / 备注：Chapter 1（Graph Laplacian）、Chapters 2 / 4（切割、流与能量）；该 cbms.pdf 为 25 页公开节选并非全书；作者在 https://fanchung.ucsd.edu/research/revised.html 另提供修订版前四章与参考文献。

### danspielman/Laplacians.jl

- 类型：源码。
- 链接：[来源](<https://github.com/danspielman/Laplacians.jl>)
- 阅读定位 / 备注：关注 approximate Cholesky、Laplacian preconditioners、spectral sparsification 的代码路径

<!-- original-references:end -->

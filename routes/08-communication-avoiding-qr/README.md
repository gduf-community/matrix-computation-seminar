# 08 · Communication-Avoiding：TSQR 与 CAQR

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

在数值正确性基础上研究 QR 的数据搬运与通信代价，逐步复现 TSQR / CAQR。

## 阶段任务

- [ ] 明确顺序分层存储和并行模型，推导 TSQR 归约树、工作量及通信成本。
- [ ] 用可验证的局部 QR 组合顺序 TSQR，检查重构、正交性和树形变化。
- [ ] 研究 CAQR、树形调度与并行通信，统一记录数值误差、字节数、消息数和时间。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：基于路线 01 QR 内核的 TSQR / CAQR。当前尚无实现。

本路线的推导与阅读笔记保存在本目录，实验按需放入 `experiments/<日期>-<主题>/` 并在此链接。本地阅读材料放入 `materials/`，默认不纳入 Git。

## 资料

<!-- resources:start -->

本区块由本轮新增的 [资料总表.csv](../../资料总表.csv) 生成；[阅读指南](../../docs/reading-guide.md) 说明教材分工与专题边界。PDF 保存在本地 `materials/`，在线材料只保存入口，实际下载结果见 [下载报告](../../docs/open-materials.md)。

### B05 · Parallel Programming for Science and Engineering

- 类型：开放教材；年份：持续更新；本地版本见下载记录。
- 阅读要求：核心教材（必须）；获取方式：下载PDF。
- 作者：Victor Eijkhout。
- 链接：[来源](<https://theartofhpc.com/pcse.html>) · [PDF](<https://raw.githubusercontent.com/VictorEijkhout/TheArtofHPC_pdfs/main/vol2/EijkhoutParallelProgramming.pdf>)
- 本地文件名：`materials/B05_Parallel_Programming_for_Science_and_Engineering.pdf`
- 阅读定位 / 备注：MPI、OpenMP、通信与并行实践；矩阵分块、Cannon/SUMMA 与并行分解配合 S02。

### P01 · SLATE: Design of a Modern Distributed and Accelerated Linear Algebra Library

- 类型：论文 补充研究；年份：2019。
- 阅读要求：补充研究；获取方式：下载PDF。
- 作者：Mark Gates et al.。
- 链接：[来源](<https://doi.org/10.1145/3295500.3356223>) · [PDF](<https://netlib.org/utk/people/JackDongarra/PAPERS/icl-utk-1351-2019.pdf>)
- 本地文件名：`materials/P01_SLATE_Design_2019.pdf`
- 阅读定位 / 备注：SLATE 初始架构与分布式加速设计；不等同于 Evolution of the SLATE Linear Algebra Library。保留原论文引用与 HTTP 403 记录。

### S02 · Parallel Matrix Computations (Gentle intro into HPC)

- 类型：大学课程讲义；年份：2022/2023 课程；PDF 版本见原文。
- 阅读要求：专题补充；获取方式：下载PDF。
- 作者：Miroslav Tůma; Charles University。
- 链接：[来源](<https://www2.karlin.mff.cuni.cz/~mirektuma/parallel_23.inc>) · [PDF](<https://www2.karlin.mff.cuni.cz/~mirektuma/ps/pp.pdf>)
- 本地文件名：`materials/S02_Parallel_Matrix_Computations.pdf`
- 阅读定位 / 备注：大学课程页面明确提供的完整课程讲义入口：分块与并行矩阵计算、Cannon、SUMMA、并行分解。课程页面为 2022/2023，PDF 本身可能持续修订。

<!-- resources:end -->

## 原始参考文献（保留）

<!-- original-references:start -->

以下保留原始引用与已有文件。原商业教材及 Chung 专著改为延伸参考，不再要求下载全文；本轮新增的核心教材与专题材料见上文。原始下载情况见 [历史记录](../../docs/resource-downloads.csv)。

### Communication-Optimal Parallel and Sequential QR and LU Factorizations

- 类型：论文 奠基方法；年份：2012。
- 作者：James Demmel; Laura Grigori; Mark Hoemmen; Julien Langou。
- 链接：[来源](<https://arxiv.org/abs/0808.2664>) · [PDF](<https://arxiv.org/pdf/0808.2664>)
- 本地文件名：`materials/01_2012_Communication_Optimal_Parallel_and_Sequential_QR_and_LU_Factorizations.pdf`
- 阅读定位 / 备注：2008 预印本，2012 SIAM J. Sci. Comput.。

### Evolution of the SLATE Linear Algebra Library

- 类型：论文 近期系统；年份：2025。
- 作者：Mark Gates et al.。
- 链接：[来源](<https://journals.sagepub.com/doi/10.1177/10943420241286531>) · [PDF](<https://journals.sagepub.com/doi/pdf/10.1177/10943420241286531>)
- 本地文件名：`materials/02_2025_Evolution_of_the_SLATE_Linear_Algebra_Library.pdf`
- 阅读定位 / 备注：期刊卷期 2025，在线发表于 2024-09；部分网络可能因期刊限制无法自动下载。

### Matrix Computations

- 类型：经典著作（延伸参考，无需下载）；年份：4th edition (2013)。
- 作者：Gene H. Golub; Charles F. Van Loan。
- 链接：[来源](<https://www.press.jhu.edu/books/title/10678/matrix-computations>)
- 阅读定位 / 备注：Chapters 3 / 5（分解与 QR）；用通信复杂度论文补充存储层级理论

### icl-utk-edu/slate

- 类型：源码。
- 链接：[来源](<https://github.com/icl-utk-edu/slate>)
- 阅读定位 / 备注：检索 QR factorization、tiles、task dependencies、MPI communication

<!-- original-references:end -->

# 09 · 分布式 GEMM：SUMMA、通信下界与 COSMA

[返回项目](../../README.md) · [实现流程](../../docs/development.md) · [性能约定](../../docs/benchmarking.md)

## 目标

在明确的进程和内存模型下，连接分布式矩阵乘法的通信下界与实际调度。

## 阶段任务

- [ ] 推导 SUMMA 的进程网格、数据分布和通信量，明确通信下界的模型与内存假设。
- [ ] 先实现单进程可检查的数据分块和调度，再接入实际 MPI 环境与局部 GEMM。
- [ ] 对照 COSMA 的分区策略，测量通信、计算重叠、负载均衡及强弱扩展。

以上为研究计划，尚未完成的任务保持未勾选；实际完成后在此链接推导、源码、测试和实验记录。

## 实现与验证入口

计划产出：分布式数据分块、SUMMA 与通信调度实验。当前尚无 MPI 依赖或实现。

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

### SUMMA: Scalable Universal Matrix Multiplication Algorithm

- 类型：论文 SUMMA 奠基；年份：1997。
- 作者：Robert A. van de Geijn; Jerrell Watts。
- 链接：[来源](<https://www.cs.utexas.edu/~rvdg/abstracts/SUMMA.html>) · [PDF](<https://sites.cs.ucsb.edu/~gilbert/cs140/old/cs140Win2009/assignments/lawn96-SUMMA.pdf>)
- 本地文件名：`materials/01_1997_SUMMA_Scalable_Universal_Matrix_Multiplication_Algorithm.pdf`
- 阅读定位 / 备注：原论文期刊 1997；所链接公开版本可能排版与期刊不同。

### Red-Blue Pebbling Revisited: Near Optimal Parallel Matrix Multiplication

- 类型：论文 通信最优 / COSMA；年份：2019。
- 作者：Grzegorz Kwasniewski et al.。
- 链接：[来源](<https://arxiv.org/abs/1908.09606>) · [PDF](<https://arxiv.org/pdf/1908.09606>)
- 本地文件名：`materials/02_2019_Red_Blue_Pebbling_Revisited_Near_Optimal_Parallel_Matrix_Multiplicatio.pdf`

### Matrix Computations

- 类型：经典著作（延伸参考，无需下载）；年份：4th edition (2013)。
- 作者：Gene H. Golub; Charles F. Van Loan。
- 链接：[来源](<https://www.press.jhu.edu/books/title/10678/matrix-computations>)
- 阅读定位 / 备注：Chapter 1（Matrix Multiplication）与并行算法相关部分

### eth-cscs/COSMA

- 类型：源码。
- 链接：[来源](<https://github.com/eth-cscs/COSMA>)
- 阅读定位 / 备注：源码中检索通信调度、processor grid、matrix partitions、GPU-aware MPI

<!-- original-references:end -->

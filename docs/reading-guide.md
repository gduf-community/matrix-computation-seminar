# 十四讲阅读指南

保持原有 14 讲的主题和顺序。新增材料采用用户给定的 B01–B07、S01–S04、P01–P02 编号；[资料总表](../资料总表.csv) 只记录本轮新增的 13 项，不重建已移除的旧清单。各讲的原始论文、源码入口和教材引用继续保留。

## 各讲的核心教材与补充材料

| 讲次 | 核心教材（必须） | 阅读定位与补充材料 |
| --- | --- | --- |
| 01 | B01 Computational Linear Algebra | QR、LU、算法分析与稳定性；S01 补充 LU、Cholesky、条件性和稳定性。 |
| 02 | B01 Computational Linear Algebra | 谱算法基础；S01 的 SVD 章节与原随机低秩论文共同覆盖 SVD、近似与误差。 |
| 03 | B02 The Science of Computing | 存储层级、数值线性代数与矩阵运算性能；S02 补充分块和并行矩阵计算。 |
| 04 | B03 Algorithms for Sparse Linear Systems | 稀疏表示、图与分解；重点关注 Cholesky 的符号/数值阶段及 LU（第 4–6 章）。 |
| 05 | B03 Algorithms for Sparse Linear Systems | 图与填充，第 8 章的重排序；结合原 AMD 与动态排序论文。 |
| 06 | B04 Spectral and Algebraic Graph Theory | 有效电阻、谱稀疏化与拉普拉斯求解；保留已有 Chung 节选和修订章节。B04 是未完成草稿。 |
| 07 | B02 The Science of Computing | 体系结构、算术、存储层级和性能模型；结合 Roofline、LIKWID 与实际实验。 |
| 08 | B05 Parallel Programming for Science and Engineering | MPI/OpenMP 与通信基础；S02 补充矩阵算法，P01 补充 SLATE 初始架构，TSQR/CAQR 仍以原论文为主。 |
| 09 | B05 Parallel Programming for Science and Engineering | 分布式并行编程与通信；S02 补充 Cannon、SUMMA 和并行分解，COSMA 与下界以原论文为主。 |
| 10 | B06 A Computational Introduction to Number Theory and Algebra | 第 14 章高斯消元、第 19 章有限域；结合 FFLAS/FFPACK。 |
| 11 | B06 A Computational Introduction to Number Theory and Algebra | 第 18 章线性递推与稀疏线性系统、第 19 章有限域；P02 补充 Block Wiedemann 线性生成器算法。 |
| 12 | B07 Data Parallel C++（2023 第二版） | 数据并行、内存与同步；S03 补充 CUDA/SIMT，S04 配合实际 Kernel 与性能分析。 |
| 13 | B07 Data Parallel C++（2023 第二版） | 异构并行基础；S03、S04 和原 FlashAttention 论文补充 NVIDIA 内核与注意力算法。 |
| 14 | B07 Data Parallel C++（2023 第二版） | 数据布局与同步基础；S03 和原 PagedAttention、SGLang、FlashInfer 论文支撑 KV Cache 与推理内核。 |

B01–B07 是核心教材，按本讲相关章节阅读。原商业教材及 Chung 专著改为延伸参考，不要求取得全文。B07 以 SYCL 为主，不能单独覆盖 NVIDIA CUDA、Tensor Core、Triton 和 FlashAttention 的专题知识。

## 在线材料入口

S01：[Fundamentals of Numerical Computation](https://fncbook.com/)，作者 Tobin A. Driscoll、Richard J. Braun。本轮只保存在线章节链接：

- 第 1 讲：[LU](https://fncbook.com/python/lu/)、[Cholesky 与矩阵结构](https://fncbook.com/python/structure/)、[QR](https://fncbook.com/python/qr/)、[条件性](https://fncbook.com/python/conditioning/)、[稳定性](https://fncbook.com/python/stability/)。
- 第 2 讲：[SVD](https://fncbook.com/python/svd/)。

S02：[Charles University 课程页面](https://www2.karlin.mff.cuni.cz/~mirektuma/parallel_23.inc) 提供 Parallel Matrix Computations 讲义入口。本次页面可以访问，但其 [PDF 链接](https://www2.karlin.mff.cuni.cz/~mirektuma/ps/pp.pdf) 返回 404；保留课程入口与下载失败记录。

S03：[NVIDIA CUDA Programming Guide](https://docs.nvidia.com/cuda/cuda-programming-guide/index.html)。优先读 [编程模型](https://docs.nvidia.com/cuda/cuda-programming-guide/01-introduction/programming-model.html)、[SIMT Kernel](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/writing-cuda-kernels.html)、[高级内核编程](https://docs.nvidia.com/cuda/cuda-programming-guide/03-advanced/advanced-kernel-programming.html)；后续按需要查阅内存与同步专题。

S04：[GPU MODE Lectures 课程索引](https://github.com/gpu-mode/lectures)。只保存索引，不下载仓库或视频：

- [Lecture 1：Profiling](https://github.com/gpu-mode/lectures/tree/main/lecture_001)、[Lecture 4：Memory Architecture](https://github.com/gpu-mode/lectures/tree/main/lecture_004)。
- [Lecture 8：Performance Checklist](https://github.com/gpu-mode/lectures/tree/main/lecture_008)、[Lecture 12：Flash Attention](https://github.com/gpu-mode/lectures/tree/main/lecture_012)、[Lecture 14：Triton](https://github.com/gpu-mode/lectures/tree/main/lecture_014)。

## 两篇论文的分工

P01 是 SLATE 2019 年的初始架构论文，不能代表后续 Evolution 论文所描述的发展。P02 研究矩阵序列线性生成器与 Block Wiedemann 的计算优化，不能替代 Coppersmith (1994) 的历史和算法基础。两篇原始论文的引用与 403 下载失败状态均保留。

本地文件、页数与下载结果见 [本轮下载报告](open-materials.md)。

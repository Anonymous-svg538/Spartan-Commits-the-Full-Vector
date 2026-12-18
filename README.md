# Spartan V1

[![CI](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/actions/workflows/ci.yml/badge.svg)](https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/actions/workflows/ci.yml)

> **This README is bilingual: the Chinese version comes first, the English original follows below.**
> 本 README 为双语：中文版在前，英文原文在后。

## 中文版

Spartan **基础协议**（定理 5.1）的从论文出发的重新实现：R1CS 编码 → 两次 sum-check → 多项式承诺 → Fiat-Shamir。

> **这里产生的证明不满足零知识性。** 轮多项式与若干打开值都是见证的线性泛函，重复观察即可恢复 `w`。缺的是什么、补在哪里、代价多大：见 `docs/zk-gap.md`。

依据：*Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*，[论文](https://eprint.iacr.org/2019/550.pdf)（ePrint 2019/550 / CRYPTO 2020），定理 4.1 + 定理 5.1 + 定理 A.1。对照工程：[`microsoft/Spartan`](https://github.com/microsoft/Spartan)（MIT）。

经 Fiat-Shamir 变换后，这是一个**非交互论证（NIARK）**：不是 NIZK（§8 零知识变换未实现），也不是 SNARK（§6 的次线性验证未实现——本验证者是 `O(n)`）。论文对"只差一次变换"的那个变体的称呼是 SpartanNIZK；那次变换的代价在 `docs/zk-gap.md` 里计价。

### 与论文唯一的一处主动偏离

论文承诺 `w~`——仅见证部分的多线性延拓——前提是不失一般性假设 `|w| = |io| + 1`（第 5.1 节），验证者再用闭式重建赋值的延拓：

```
Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])
```

**本 crate 把整个 `Z = (io, 1, w)` 作为一个 `m = 2^s` 项的向量来承诺**——公共块 `(io, 1)` 先补零到 2 的幂，`m` 再取下一个 2 的幂。没有任何东西需要重建，因此闭式被**公共块检查**取代：验证者在 transcript 选定的、前导坐标为零的点上求值承诺向量，并经第二次求值证明与自己持有的 `(io, 1)` 的延拓比较。

动机是解除论文对见证长度的限制：论文的布局要求 `|w| <= m/2`，于是 `2^20` 个见证在那边会被逼到 `m = 2^21`，且每个夹具都必须虚构一个 `m/2` 大小的公共块；本布局让 `m` 跟随电路本身（`|w| = 2^20 - 16` 时仍是 `m = 2^20`）。代价是用一个限制换另一个限制，外加一步：承诺覆盖 `m` 项而非 `m/2`；公共块检查是第二次求值证明（`2^20` 时 +1,280 B）；公共块本身必须是 2 的幂——这是论文没有的、对 `|io|` 的约束，`k/|F|` 可靠性项（`k = log2(|io| + 1)`）正由此而来。完整账目：`docs/divergences.md` 第 1 条。

### 成本：本实现 vs 论文 vs 上游

下列数字均为同机、release、单线程、`-C target-cpu=native`（CPU 型号见"环境"）。每行都带日期与 harness；出处规则是 `docs/acceptance.md`。

**`2^20` 实例**（2026-12-06 UTC+8，`tests/numbers.rs`，五次中位数）：

| | 证明 | 证明者 | 验证者 |
|---|---|---|---|
| 本 crate | **38,820 B**（0.79x） | **4,004 ms** `[3,919, 4,029]`（0.89x） | **215 ms** `[215, 221]`（0.59x） |
| 论文（图 7-8） | 48 KB | 4.5 s | -- |

同机 `2^20` 下对 `microsoft/Spartan`（difftest 跑）：证明者 4,162 vs 3,258 ms（**1.3x**），验证者 222 vs 326 ms（**0.7x**）。

**同一管线在四个规模**（`benches/snark.rs`，2026-12-07 UTC+8，每个规模一次、无预热——这是对标论文图 7/8 的单次测量，不是中位数）：

| m | Hyrax 布局 | 证明者 | 验证者 | 证明 | 每承诺项字节 |
|---|---|---|---|---|---|
| 2^14 | 128 x 128 | 70 ms | 13 ms | 8,372 B | 0.51 |
| 2^16 | 256 x 256 | 260 ms | 30 ms | 13,060 B | 0.20 |
| 2^18 | 512 x 512 | 993 ms | 75 ms | 21,844 B | 0.08 |
| 2^20 | 1024 x 1024 | 3.86 s | 212 ms | 38,820 B | 0.04 |

"每承诺项字节"是证明大小除以承诺向量 `Z` 的项数（即承诺长度 `m`），就是承诺被更多项摊薄时缩小的那一列。`2^20` 行与上表的中位数互相印证（38,820 B；3.86 s 对五次中位数 4,004 ms——harness 不同，各自标注）。

**两种布局分道扬镳之处**（`difftest/tests/boundary.rs`，2026-12-07 UTC+8；`2^18` 行是 release 档，本 crate 三次中位数、上游一次；`2^10` 行是同一组实验在廉价规模上、经 `BOUNDARY_SCALE=10` 覆盖开关以同样方式测得）。两个实现跑同一个电路；差别只在各自补零什么，立方体随之而定——这里的立方体指两次 sum-check 所跑的、边长为承诺总长的超立方体：本侧是 `m = 2^s`，对侧是上游总长 `|Z|`。论文的计数 `|io|` 与 `|w|`、上游的总长 `|Z|`，在表内省去竖线拼写——单元格里出现字面竖线会在不认代码段的渲染器里把行拆开——但它们是同一个量：

| 规模 | 电路 | 本 crate `m` | 上游总长 | 证明者，本 / 上游 | 证明，本 / 上游 |
|---|---|---|---|---|---|
| 2^18 | io = 2, w = 2^18 - 4 | 2^18 | 2^19 | 995 / 904 ms | 21,844 / 30,528 B |
| 2^18 | io = 3, w = 2^18 - 4 | 2^18 | 2^19 | 994 / 886 ms | 21,844 / 30,528 B |
| 2^18 | io = 4, w = 2^18 - 4 | 2^19（块补零使立方体翻倍） | 2^19 | 2,047 / 882 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 2 | 2^18 | 2^19 | 994 / 875 ms | 21,844 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 1 | 2^19 | 2^19 | 2,021 / 872 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 | 2^19 | 2^19 | 2,033 / 871 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 + 1 | 2^19 | 2^20 | 2,022 / 1,587 ms | 22,268 / 31,280 B |
| 2^10 | io = 2, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 3, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 4, w = 2^10 - 4 | 2^11（块补零使立方体翻倍） | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 2 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 1 | 2^11 | 2^11 | 14 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 | 2^11 | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 + 1 | 2^11 | 2^12 | 14 / 19 ms | 4,540 / 10,160 B |

把每一对当"前/后"读，任一规模皆然。增大 `io` 只推动本 crate：上游从不看公开侧，所以每个规模前三行它的总长不动，而块补零在 `io = 4` 处把我们的立方体翻倍。增大 `w` 则双方都动，只差一个条目。在 `2^18`（release），立方体相等意味着本 crate 的证明者慢 **2.3x**（`w = 2^18 - 1` 行：2,021 对 872 ms）；紧贴边界内侧时立方体减半、证明者只慢 **+14%**（`w = 2^18 - 2` 行：994 对 875 ms）。两种布局在只差一个条目的电路上各自收取 2 倍（此处 `2^18 - 1`，上游 `2^18 + 1`）——那一个偏移正是公共块的两个槽位。`2^10` 上比值相同：`io = 4` 处块补零代价 1.9x（7 到 13 ms）而上游停在 12 ms；`w = 2^10 + 1` 处上游自己的翻倍花掉 12 到 19 ms。同一测试的 debug 烟测形式约 27 秒打印同一图案、不带 release 计时（见"运行命令"）。同表的 2026-12-05 一轮与两组实验的完整记录：`docs/notes/2026-12-05-what-a-boundary-costs.md`。

**差异为何如此：**

上面的对比在一个重要意义上同类：**双方都没有实现论文的 §6 计算承诺**，因此两个验证者都要读整个实例、两个验证时间都是线性的——这就是为什么它们是几百毫秒而不是微秒，也是表格止步于论文 SpartanNIZK 档的原因。次线性的 SpartanSNARK 档是 §6 添加的，此处不在范围（`docs/scope.md`）。其余差异：

1. **承诺布局**（即上面那处偏离）。立方体相等时本 crate 承诺 `m` 项、论文形态承诺 `m/2` 项，而承诺约占证明者四分之三——于是贵一倍。这就是第 2 行的 2.3x；其镜像在第 3 行：布局让立方体减半，只剩 +14%。
2. **公共块检查**花掉第二次求值证明：`2^20` 时 +1,280 B（约占证明 3%），时间几乎为零。
3. **未实现 §8 零知识机构**（盲化、知识证明），因此证明比上游 NIZK 小：立方体相等时 22,268 对 30,528 B（27%）。补回来要多少在 `docs/zk-gap.md` 计价：论文的 §8 变换使证明者约 ×8、证明约 ×3；本机实测证明者约 6.4x（`2^20` 时约 25 s）。
4. **两个与安全相关的选择构成其余差距**（`docs/divergences.md` 第 3、4 条）：预计算生成元表上的变时 MSM，以及本 crate 自有的 4x64 Montgomery 域算术（每次乘法 14.6 ns，对 dalek 的 66.5）。每条都记录了必须回退的条件。它们与"求值表只建一次、双方共享"一起，也是验证者最终比上游**快**的原因（222 对 326 ms）。
5. `2^20` 时证明者各阶段（与 2026-12-03 UTC+8 那一行并列）：`commit` 2.88 s（74%），sum-check #1 0.48 s（12%），`v_abc` 0.07 s，sum-check #2 0.31 s（8%），两次求值论证 0.16 s。走到这里是 2026-12-03 的七项改动（拒绝检查一项次日又改），每项一页（`docs/notes/2026-12-03-*.md`）：①承诺改用 dalek 变时多标量例程——一次 MSM 代替 1,024 行逐行点乘；②每个 sum-check 轮一次遍历——消息所需的 ℓ 个值（g(0)、g(2)、…、g(ℓ)）一趟读完；g(1) 证明者根本不计算，验证者按 g(0)+g(1)=e 重建；③共享求值表——eq 表只建一次、各步复用；④`eq~(tau, .)` 从 `G` 提出——成为公共因子，不再逐被加项重算；⑤变时 MSM——用常数时间点乘换速度；⑥拒绝检查不再单独全表遍历——12-03 改读第 1 轮样本，次日 g(1) 下线后改为逐行核对 `rows_hold`（`2^20` 时 12 ms，替代旧全扫的 611 ms）；⑦域重写——自研 4x64 Montgomery 算术替换 dalek 的 `Scalar`。

### 与对照工程的重叠

本 crate 根据论文理论实现、而非照抄既有工程，重叠是实测而非声称：注释与连续两行均无双方共有；3,290 行非平凡代码中 15 行重合（`pub fn len(&self) -> usize`、`use core::ops::...`）；标识符改名后最长的相同 token 串是 29 个 token——约三行——出现在两处：定义 2.2 的行谓词（`all rows: az[i] * bz[i] == cz[i]`）与 `eq` 表倍增循环。两者都是定义的自然转写，属于重新实现已发表算法无法避免的结构性相似。对照工程的 `§8` 零知识层与其 merlin transcript 未在此重现，其余每一处偏离都记录在 `docs/divergences.md`。

对照工程：[`microsoft/Spartan`](https://github.com/microsoft/Spartan)（MIT）。`difftest/` 在锁定的修订 `d62b961` 上把该 crate 与本 crate 并排运行，比对接受/拒绝判定与同机计时。

### 试用

在仓库根目录、装有 Rust 工具链（`rustup`，版本由 `rust-toolchain.toml` 锁定）：

```bash
cargo test
```

首次运行会下载三个直接依赖（约 25 MB、约 10 s），此后全部离线。全部 13 个测试目标全绿——182 个测试，178 个通过、4 个忽略：`2^20` 测量（release 约 25 s；debug 构建只跑一次 `2^12` 并明说，因为 `2^20` 五个证明在那边要约 40 分钟）、黄金摘要再生成器（`-- --ignored regenerate --nocapture` 打印值而非校验）、fuzz 种子写入器、以及与被替换算术对标的域微基准。默认运行里 `tests/golden.rs` 约占 5 s，因为它产出三个真实证明；这是钉住字节的代价。

```bash
cargo test -- --list --ignored     # 只看它是什么，不运行
```

无配置、无密钥、无数据文件：干净克隆加 `cargo test` 就是全部准备。

### 状态

本工程实现了论文的一部分理论（基础协议，定理 5.1），论文其余部分留待将来实现。以下条目以陌生人可亲自核对的陈述形式呈现：

- **单元与对抗覆盖。** 每个模块有单元测试；对抗用例包括截断、非规范编码、形状混淆、重放、64 位翻转扫描、代数变换（放缩的证明、平移的承诺、对调的求值证明、同度数轮重排）、公共块篡改、生成实例上的性质检验、以及一个能抵达第二个 sum-check 最终比较的撒谎证明者。
- **与对照工程一致。** 同一电路在锁定修订上对 `microsoft/Spartan` 运行，判定在本机与工具链上比对（上游 API 不暴露其中一种比较）。
- **解析器的覆盖率引导模糊测试。** 121 秒 864,031 次执行（2026-12-06 UTC+8）：无崩溃、无超时、无内存耗尽。
- **实测数字**（2026-12-06 UTC+8）：证明 0.79x 论文、证明者 0.89x、验证者 0.59x——三项都在界内。

`python scripts/check.py --full` 重跑以上全部（约 3.5 分钟）；快速门禁约 25 秒。

### 历史

本实现自 2026-11-16 起以本地项目形式开发、当时无版本控制；git 于 2026-12-05 启用，此前的工作作为一个初始导入进入仓库，仓库于 2026-12-07 发布——因此提交历史与 `docs/notes/` 里记录的时间线不对应。本文所有日期均为 UTC+8，即本机本地时间。

### 本实现不做什么

- **不零知识。** v1 是非 ZK 内核；三处泄露点及其代价在 `docs/zk-gap.md`。
- **无 §6 计算承诺**，因此验证对陈述是线性的（`O(n)`，`2^20` 时 215 ms）而非多重对数。这就是本档与论文完整 SNARK 的差距。
- **无 §7 SPARK**（数据并行与 RAM 证明），也**无 §8 零知识变换**。
- **无 CLI、无实例文件格式。** 库接收 Rust 值；唯一的文件读取器在 `examples/cubic.rs`，刻意放在 crate 之外。
- **未经第三方审计。** 论文自己的数字来自与本机不同的硬件，因此 2x 容差是跨机对比而非同类对比；"成本"一节里与上游的同机对比才是同类部分。

### 环境

- Windows 11 + git-bash；`rustc` / `cargo` 经 `rust-toolchain.toml` **锁定到 1.98.0**（锁定而非浮动 `stable`，使基准数字跨会话可比）
- 基准必须单线程运行（crate 不产生线程、无多核 feature）
- `.cargo/config.toml` 设 `-C target-cpu=native`，与对照工程一致；发布任何数字都要附 CPU 型号（本机：AMD Ryzen 7 9700X）。

### 运行命令

只需 Rust 工具链：首次构建下载三个直接依赖（`curve25519-dalek 4.1.3`、`rand 0.8.8`、`sha3 0.10.8`；共 18 个 crate、约 25 MB 缓存，正常连接约 10 s）。版本与校验和由提交的 `Cargo.lock` 锁定，下载可复现。离线机器：在联网机器上跑一次 `cargo vendor <dir>` 并让 `.cargo/config.toml` 指向它；镜像（`[source.crates-io] replace-with = ...`）同样可行，是防火墙后的常见做法。

```bash
# 一切必须成立的东西，失败最快的先跑：fmt、clippy、doc、测试、基准——
# 基准带断言，而 `cargo test` 从不编译它们。
python scripts/check.py          # 约 25 秒

# 同上再加数字与差分层（约 3.5 分钟）
python scripts/check.py --full

# 可运行的演示：论文的三次电路，内置或写入再从两个文本文件读回
cargo run --release --example cubic
cargo run --release --example cubic -- write instance.txt witness.txt
cargo run --release --example cubic -- instance.txt witness.txt

# --full 跑的东西，逐条分开，如果你想单独跑
python scripts/mutate.py                                       # 套件能否发现单行 bug？
cargo test --release --test numbers -- --ignored --nocapture   # 2^20 那一行，5 次
cargo bench --bench snark                                      # 规模表，2^14 ... 2^20
cargo test --manifest-path difftest/Cargo.toml --release       # 差分层

# 已发布的 2^18 边界表（"成本"一节的各行；约 65 秒，不在 --full 内）
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture

# 同表的 2^10 各行（廉价规模上的 release 计时，一秒内）
BOUNDARY_SCALE=10 cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
# 以上命令按 git-bash 书写（见"环境"）；PowerShell 里行首环境变量前缀不成立，改用
# $env:BOUNDARY_SCALE = "10"（只作用于当前窗口）先设再跑，或经
# cmd /c "set BOUNDARY_SCALE=10&& cargo test ..." 中转

# 性质检验：随机实例必须通过，翻转一位必须不通过，解析器必须是全函数
cargo test --test properties

# 每个 #[ignore] 测试最便宜（debug/烟测）的形式；release 形式写在 ignore 字符串里
cargo test --test numbers -- --ignored --nocapture                                   # 2^12 烟测，一个证明
cargo test --test golden regenerate -- --ignored --nocapture                         # 打印摘要
cargo test --test properties write_fuzz_seed -- --ignored                            # 重写 fuzz 种子
cargo test --lib speed_against_the_field_it_replaced -- --ignored --nocapture      # 域微基准
cargo test --manifest-path difftest/Cargo.toml --test boundary -- --ignored --nocapture  # 2^10 烟测，一次
cargo test --manifest-path difftest/Cargo.toml --test diff -- --ignored --nocapture      # 2^15，约 37 秒

# 解析器的覆盖率引导模糊测试（在 fuzz/ 下，nightly；还需要地址消毒器运行时）
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```

fuzz 目标位于 `fuzz/` 且被排除在工作区外，因此从不随套件运行。`fuzz/corpus/parse/honest-2^3` 是由 `cargo test --test properties write_fuzz_seed -- --ignored` 产出的种子，线格式变更后重新生成——陈旧种子是 harness 第一个拒绝的东西，因为它断言判定与出处一致（只允许那一个字节串被接受）。其余 49 个语料条目是 2026-12-06（UTC+8）一役的最小化输出（见审计）：它们解析或被拒绝、无一被接受，使未来的运行从覆盖而不是单一种子起步。在 Windows 主机上缺 LLVM ASAN 运行时会导致链接失败（`LNK1104: clang_rt.asan_dynamic_runtime_thunk`）；目标在 WSL 或 Linux 主机上运行，那里 `cargo +nightly fuzz run parse` 无需额外参数。2026-12-06（UTC+8）一役是 WSL Ubuntu 22.04（nightly、cargo-fuzz 0.13.2、ASAN）：121 秒 864,031 次执行，无崩溃、超时或 OOM。

### 模块 → 论文对照

实现论文内容的模块各带一个 `PAPER_REF` 常量，指明其章节与印刷页（例外：工程自有的 `errors`、测试专用的 `field_legacy` 与 `test_support`）。

| 模块 | 论文位置 |
|---|---|
| `field` | §2.1（p. 8）；库选择在 §9（p. 31） |
| `group` | §2.4（pp. 11-12）；§9 的 ristretto255 群（p. 31） |
| `transcript` | §5.2 收尾段（p. 22）、§8（p. 31） |
| `sumcheck`（含轮多项式） | §3（pp. 12-15）、图 3（p. 13）、§5.1 第 5 与 11 步（p. 20） |
| `mle` | §2.3（p. 10）、§7.2.3 优化 4（p. 30） |
| `r1cs` | 定义 2.1（p. 8）、§5.1 第 16 步（p. 20） |
| `encoding` | 定理 4.1（p. 16）、§4、引理 5.1（p. 19） |
| `protocol` | §5.1（pp. 18-21）、§5.2（p. 22）、§8（p. 31） |
| `proof` | §5.1（pp. 20-21）、§5.2（p. 22）——对象与其字节格式 |
| `errors` | — |
| `pcs/{toy,hyrax}` | 定义 2.11（pp. 11-12）、§2.4、[103] Hyrax |

页码是 ePrint PDF 的印刷页脚（40 页）。两个容易弄错的锚点值得一提：引理 A.1（连同 `(6 log m + 1)/|F|` 界）在 **p. 40**，协议第 5-17 步在 **p. 20**。

布局刻意小于对照工程：`sparse_mlpoly` 与 `product_tree`（合计 2,153 行）只服务 §7、未镜像；`timer`、`math`、`random` 由 std / `rand` 覆盖。原 `unipoly` 并入 `sumcheck`，`r1csproof` + `nizk` 并入 `protocol`——证明对象与其字节格式拆出为 `proof`，因为其中没有一行是协议逻辑。

### 文档

- `docs/scope.md` — 范围、明确的非目标、依赖政策、**哪些是我们的、哪些是库提供的**、止损线
- `docs/acceptance.md` — 四层验收、数字阈值、每个发布数字必须满足的出处规则
- `docs/zk-gap.md` — 三处泄露点、两个插入点
- `docs/divergences.md` — 实现刻意偏离论文之处，以及替代论文免费获得的那条性质的是什么
- `docs/notes/` — 每坑一页，索引在 `docs/notes/README.md`

### 依赖政策（摘要）

主 crate 恰好依赖三个 crate，全在白名单内：`curve25519-dalek`（域 + 群）、`rand`（RNG）、`sha3`（transcript 的哈希）。主 crate **禁止**依赖任何已实现 sum-check 或 R1CS 证明系统的 crate。差分测试所用的对照工程在独立的 `difftest/` crate 中（锁定 `d62b961`）。

### 致谢

本实现、笔记与审计在 Hermes agent 框架（运行 DeepSeek 模型）协助下起草；每个设计决定与每个发布数字都经作者核验——唯二例外是模糊测试与变异测试工具（`fuzz/` 与 `scripts/mutate.py`），由 AI agent 产出、未经人工审核，以及 `field.rs` 中 4×64 的蒙哥马利（Montgomery）算术实现——本人并未对其进行人工复核，而是通过与原有实现进行对比测试来完成验证。

### 许可证

MIT。见 `LICENSE`。

---

## English version

A from-the-paper reimplementation of Spartan's **base protocol** (Theorem 5.1):
R1CS encoding -> two sum-check invocations -> polynomial commitment -> Fiat-Shamir.

> **The proof produced here is NOT zero-knowledge.** The round polynomials and
> several opened values are linear functionals of the witness, so repeated
> observations recover `w`. What is missing, where it plugs in, and what it
> costs: see `docs/zk-gap.md`.

Basis: *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*,
[Paper](https://eprint.iacr.org/2019/550.pdf) (ePrint 2019/550 / CRYPTO 2020), Theorem 4.1 +
Theorem 5.1 + Theorem A.1. Comparison baseline:
[`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).

With Fiat-Shamir this is a **non-interactive argument (a NIARK)**: not a NIZK (the §8
zero-knowledge transform is not implemented) and not a SNARK (neither is §6's sublinear
verification -- this verifier is `O(n)`). The paper's label for the variant one transform away
is SpartanNIZK; what that transform costs is priced in `docs/zk-gap.md`.

## The one deliberate divergence from the paper

The paper commits to `w~`, the multilinear extension of the witness alone, under the WLOG
`|w| = |io| + 1` (Section 5.1), and rebuilds the assignment's extension by the closed form

```
Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])
```

**This crate commits to all of `Z = (io, 1, w)` as one vector of `m = 2^s` entries** -- the
public block `(io, 1)` rounded up to a power of two, then `m` the next power of two. Nothing is
left to rebuild, so the closed form is replaced by a **public-block check**: the verifier
evaluates the committed vector at a transcript-chosen point whose leading coordinates are zero
and compares it with its own `(io, 1)`'s extension, through a second evaluation proof.

The motivation was to lift the paper's restriction on the witness length: the paper's layout needs
`|w| <= m/2`, so a `2^20` witness forces `m = 2^21` there and every fixture has to invent a public
block of size `m/2`; this layout lets `m` follow the circuit as written (`|w| = 2^20 - 16` keeps
`m = 2^20`). The cost is one restriction traded for another, plus one extra step: the commitment
covers `m` entries instead of `m/2`; the public-block check is a second evaluation proof
(+1,280 B at `2^20`); and the block itself must be a power of two -- a constraint on `|io|` where
the paper had none -- which is where the `k/|F|` soundness term (`k = log2(|io| + 1)`) comes from.
The full accounting: `docs/divergences.md` entry 1.

## Cost: this crate against the paper and against upstream

All numbers below are same-machine, release, single-threaded, `-C target-cpu=native` (CPU model
in Environment). Each row carries its date and its harness; the provenance rule is
`docs/acceptance.md`.

**The `2^20` instance** (2026-12-06 UTC+8, `tests/numbers.rs`, median of five):

| | proof | prover | verifier |
|---|---|---|---|
| this crate | **38,820 B** (0.79x) | **4,004 ms** `[3,919, 4,029]` (0.89x) | **215 ms** `[215, 221]` (0.59x) |
| the paper (Figs. 7-8) | 48 KB | 4.5 s | -- |

Against `microsoft/Spartan` at `2^20` on this machine (the difftest run):
prover 4,162 vs 3,258 ms (**1.3x**), verifier 222 vs 326 ms (**0.7x**).

**The same pipeline at four scales** (`benches/snark.rs`, 2026-12-07 UTC+8, one run per size, no
warm-up -- single measurements for the paper's Fig. 7/8 comparison, not medians):

| m | Hyrax layout | prover | verifier | proof | bytes per committed entry |
|---|---|---|---|---|---|
| 2^14 | 128 x 128 | 70 ms | 13 ms | 8,372 B | 0.51 |
| 2^16 | 256 x 256 | 260 ms | 30 ms | 13,060 B | 0.20 |
| 2^18 | 512 x 512 | 993 ms | 75 ms | 21,844 B | 0.08 |
| 2^20 | 1024 x 1024 | 3.86 s | 212 ms | 38,820 B | 0.04 |

"Bytes per committed entry" is the proof size divided by the committed length `m` -- the number
of entries in the committed vector `Z` -- the column that shrinks as the commitment amortizes
over more entries. The `2^20` row agrees with the median table above (38,820 B; 3.86 s against
the 4,004 ms median of five -- different harness, both labeled).

**Where the two layouts part company** (`difftest/tests/boundary.rs`, 2026-12-07 UTC+8; the
`2^18` rows are release, median of three for this crate and one run for upstream; the `2^10`
rows are the same experiments at the cheap scale, measured the same way through the
`BOUNDARY_SCALE=10` override). Both implementations run the same circuit; they differ only in
what each pads, and the cubes follow -- a cube is the hypercube the two sum-checks run over,
its side the committed total: `m = 2^s` on this side, upstream's total `|Z|` on theirs. The
paper's counts `|io|` and `|w|`, and upstream's total `|Z|`, are spelled without the bars
inside the table -- a literal pipe character in a cell is what splits the row in renderers that
do not honour code spans -- but they are the same quantities:

| scale | circuit | this crate `m` | upstream total | prover, ours / upstream | proof, ours / upstream |
|---|---|---|---|---|---|
| 2^18 | io = 2, w = 2^18 - 4 | 2^18 | 2^19 | 995 / 904 ms | 21,844 / 30,528 B |
| 2^18 | io = 3, w = 2^18 - 4 | 2^18 | 2^19 | 994 / 886 ms | 21,844 / 30,528 B |
| 2^18 | io = 4, w = 2^18 - 4 | 2^19 (block pad doubles the cube) | 2^19 | 2,047 / 882 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 2 | 2^18 | 2^19 | 994 / 875 ms | 21,844 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 1 | 2^19 | 2^19 | 2,021 / 872 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 | 2^19 | 2^19 | 2,033 / 871 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 + 1 | 2^19 | 2^20 | 2,022 / 1,587 ms | 22,268 / 31,280 B |
| 2^10 | io = 2, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 3, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 4, w = 2^10 - 4 | 2^11 (block pad doubles the cube) | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 2 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 1 | 2^11 | 2^11 | 14 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 | 2^11 | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 + 1 | 2^11 | 2^12 | 14 / 19 ms | 4,540 / 10,160 B |

Read the pairs as before/after, at either scale. Growing `io` moves only this crate: upstream
never looks at the public side, so its total stays put across each scale's first three rows
while the block pad doubles our cube at `io = 4`. Growing `w` moves both, one entry apart. At
`2^18` (release), equal cubes mean this crate's prover is **2.3x** slower (the `w = 2^18 - 1`
row: 2,021 against 872 ms) and one entry inside the boundary, its cube is half and the prover
is only **+14%** (the `w = 2^18 - 2` row: 994 against 875 ms). The two layouts charge their
factor of two at circuits one entry apart (`2^18 - 1` here, `2^18 + 1` upstream) -- that offset
is the public block's two slots. The same ratios hold at `2^10`: the block pad at `io = 4`
costs 1.9x (7 to 13 ms) while upstream stays at 12 ms, and upstream's own doubling at
`w = 2^10 + 1` costs it 12 to 19 ms. The debug smoke form of the same test prints the pattern
in about 27 s without release timings (Running). The 2026-12-05 run of the same table, with
the two experiments written out:
`docs/notes/2026-12-05-what-a-boundary-costs.md`.

**Why the differences are what they are:**

The comparison above is like for like in one important way: **neither side implements the paper's
§6 computation commitment**, so both verifiers read the whole instance and both verification
times are linear -- that is why they are hundreds of milliseconds rather than microseconds, and
why the tables stop at the paper's SpartanNIZK tier. The sublinear SpartanSNARK tier is what §6
adds, and it is out of scope here (`docs/scope.md`). The remaining differences:

1. **The commitment layout** (the divergence above). Equal cubes mean this crate commits `m`
   entries where the paper's form commits `m/2`, and the commitment is about three quarters of
   the prover -- so it costs twice as much. That is the 2.3x in row 2; its mirror is row 3,
   where the layout halves the cube and only +14% is left.
2. **The public-block check** costs a second evaluation proof: +1,280 B at `2^20` (~3% of the
   proof) and little time.
3. **No §8 zero-knowledge machinery** (blinds, proofs of knowledge) is implemented, so proofs
   are smaller than upstream's NIZK: 22,268 against 30,528 B at equal cubes (27%). What putting
   it back would cost is priced in `docs/zk-gap.md`: the paper's §8 transform multiplies its
   prover by ~8x and its proof by ~3x; measured here, ~6.4x on the prover (about 25 s at `2^20`).
4. **Two security-relevant choices make up the rest of the gap** (`docs/divergences.md` entries
   3 and 4): variable-time MSM over precomputed generator tables, and this crate's own 4x64
   Montgomery field arithmetic (14.6 ns per multiply against dalek's 66.5). Each entry records
   the condition under which it must be reverted. They are also why the verifier ends up
   **faster** than upstream's (222 vs 326 ms), together with evaluation tables built once and
   shared.
5. The prover's stages at `2^20` (alongside the 2026-12-03 UTC+8 row): `commit` 2.88 s (74%),
   sum-check #1 0.48 s (12%), `v_abc` 0.07 s, sum-check #2 0.31 s (8%), the two evaluation
   arguments 0.16 s. Getting there took the seven 2026-12-03 changes, one page each in
   `docs/notes/2026-12-03-*.md` (the refusal check was revised again the next day):
   (i) the commitment moves to dalek's vartime multiscalar routine -- one MSM instead of
   1,024 row-by-row scalar products; (ii) one traversal per sum-check round -- the ell
   values the message carries, g(0), g(2), ..., g(ell), accumulated in a single pass (g(1)
   is never computed by the prover: the verifier rebuilds it from g(0)+g(1)=e); (iii) shared evaluation tables -- one eq table
   built once and reused by every step; (iv) `eq~(tau, .)` factored out of `G` -- a common
   factor, no longer recomputed per summand; (v) vartime MSM -- constant-time scalar
   multiplication traded for speed; (vi) the refusal check stops paying a full-table sweep --
   round 1's samples from 12-03, then the rows (`rows_hold`, 12 ms at `2^20` against the old
   sweep's 611 ms) once g(1) left the wire; (vii) the field rewrite -- this crate's own 4x64
   Montgomery arithmetic replaces dalek's `Scalar`.

## The overlap with upstream

This crate was implemented from the paper's theory rather than copied from the existing
implementation, and the overlap is measured rather than asserted: no comment and no two
consecutive lines are common to both, 15 of 3,290 non-trivial lines coincide
(`pub fn len(&self) -> usize`, `use core::ops::...`), and after renaming identifiers the
longest identical token run is 29 tokens -- about three lines -- in two places: the row
predicate of Definition 2.2 (`all rows: az[i] * bz[i] == cz[i]`) and the `eq`-table doubling
loop. Both are the one natural transcription of a definition, which is the kind of structural
similarity a reimplementation of a published algorithm cannot avoid. Upstream's `§8`
zero-knowledge layer and its merlin transcript are not reproduced here, and
`docs/divergences.md` records every other deviation.

Comparison baseline: [`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).
`difftest/` runs that crate at the pinned revision `d62b961` side by side with this one, for the
accept/reject verdicts and for the same-machine timing comparison.

## Try it

From the repository root, with a Rust toolchain installed (`rustup`, version pinned by
`rust-toolchain.toml`):

```bash
cargo test
```

First run also downloads the three direct dependencies (~25 MB, ~10 s), after which everything
is offline. All 13 test targets are green -- 182 tests, 178 passing and four ignored: the `2^20`
measurement (about 25 s in release; in a debug build it runs once at `2^12` and says so,
because five proofs at `2^20` take about 40 minutes there), the golden-digest regenerator
(`-- --ignored regenerate --nocapture` prints the values instead of checking them), the
fuzz-seed writer, and the field micro-benchmark against the arithmetic it replaced.
`tests/golden.rs` takes about 5 s of the default run, because it produces three real proofs;
that is the price of pinning bytes.

```bash
cargo test -- --list --ignored     # what it is, without running it
```

No configuration, no keys, no data files: a clean clone plus `cargo test` is the whole setup.

## Status

This crate implements part of the paper's theory (the base protocol, Theorem 5.1); the rest of the paper is future work. The entries below are claims a stranger can check:

- **Unit and adversarial coverage.** Every module has unit tests; the adversarial cases include
  truncation, non-canonical encodings, shape confusion, replay, a 64-flip sweep, the algebraic
  transforms (a scaled proof, a shifted commitment, swapped evaluation proofs, same-degree round
  reordering), public-block tampering, properties over generated instances, and a lying prover
  that reaches the second sum-check's final comparison.
- **Agreement with upstream.** The same circuits run against
  `microsoft/Spartan` at the pinned revision and the verdicts are compared on this machine and
  toolchain (one comparison upstream's API does not expose).
- **Coverage-guided fuzzing of the parser.** 864,031 executions in 121 s (2026-12-06 UTC+8): no crash,
  timeout, or out-of-memory.
- **The measured numbers** (2026-12-06 UTC+8): proof 0.79x the paper's, prover 0.89x, verifier 0.59x --
  all three inside their bounds.

`python scripts/check.py --full` reruns all of the above (about 3.5 min); the fast gate takes
about 25 s.

## History

The implementation was developed from 2026-11-16 onward as a local project without version
control; git was adopted on 2026-12-05, when the work to that point went in as one initial
import, and the repository was published on 2026-12-07 -- so the commit history does not
mirror the timeline recorded in `docs/notes/`. All dates here are UTC+8, the machine's local
time.

## What this does not do

- **No zero knowledge.** v1 is the non-ZK kernel; the three leakage points and their cost are in
  `docs/zk-gap.md`.
- **No §6 computation commitment**, so verification is linear in the statement (`O(n)`, 215 ms at
  `2^20`), not polylogarithmic. That is the difference between this tier and the paper's full SNARK.
- **No §7 SPARK** (data-parallel and RAM proofs) and **no §8 zero-knowledge transform**.
- **No CLI and no instance file format.** The library takes Rust values; the only file reader is in
  `examples/cubic.rs`, deliberately outside the crate.
- **Not audited by a third party.** The paper's own numbers come from different hardware than this
  machine, so the 2x tolerance is a cross-machine comparison, not a like-for-like one; the
  same-machine comparisons against upstream in the Cost section are the like-for-like part.

## Environment

- Windows 11 + git-bash; `rustc` / `cargo` **pinned to 1.98.0** via `rust-toolchain.toml`
  (pinned, not floating `stable`, so benchmark numbers stay comparable across sessions)
- Benchmarks must run single-threaded (the crate spawns no threads and has no multicore feature)
- `.cargo/config.toml` sets `-C target-cpu=native`, matching upstream;
  record the CPU model next to any published number (this machine: AMD Ryzen 7 9700X).

## Running

Nothing but a Rust toolchain is needed: the first build downloads the three direct dependencies
(`curve25519-dalek 4.1.3`, `rand 0.8.8`, `sha3 0.10.8`; 18 crates and ~25 MB of cache in total,
about 10 s on a normal connection). Versions and checksums are pinned by the committed
`Cargo.lock`, so the download is reproducible. Offline machines: run `cargo vendor <dir>` once on
a connected machine and point `.cargo/config.toml` at it; a mirror
(`[source.crates-io] replace-with = ...`) also works and is the usual answer behind a firewall.

```bash
# Everything that has to hold, fastest failure first: fmt, clippy, doc, tests, and the benches --
# the benches carry assertions, and `cargo test` never compiles them.
python scripts/check.py          # about 25 s

# The same plus the numbers and the differential layer (about 3.5 min)
python scripts/check.py --full

# A runnable demo: the paper's cubic circuit, built in or dumped to and read from two text files
cargo run --release --example cubic
cargo run --release --example cubic -- write instance.txt witness.txt
cargo run --release --example cubic -- instance.txt witness.txt

# What --full runs, one at a time, if you want them separately
python scripts/mutate.py                                       # does the suite notice single-line bugs?
cargo test --release --test numbers -- --ignored --nocapture   # the 2^20 row, 5 runs
cargo bench --bench snark                                      # scaling table, 2^14 ... 2^20
cargo test --manifest-path difftest/Cargo.toml --release       # the differential layer

# The published 2^18 boundary table (the Cost section's rows; about 65 s, not part of --full)
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture

# The 2^10 rows of the same table (release timings at the cheap scale, under a second)
BOUNDARY_SCALE=10 cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
# The commands are git-bash (see Environment); PowerShell has no inline env prefix, so set it
# first with $env:BOUNDARY_SCALE = "10" (this window only), or go through
# cmd /c "set BOUNDARY_SCALE=10&& cargo test ..."

# Property tests: a random instance must verify, a flipped bit must not, the parser must be total
cargo test --test properties

# Every #[ignore] test in its cheapest (debug/smoke) form; the release forms live in the ignore strings
cargo test --test numbers -- --ignored --nocapture                                   # 2^12 smoke, one proof
cargo test --test golden regenerate -- --ignored --nocapture                         # prints the digests
cargo test --test properties write_fuzz_seed -- --ignored                            # rewrites the fuzz seed
cargo test --lib speed_against_the_field_it_replaced -- --ignored --nocapture      # field micro-benchmark
cargo test --manifest-path difftest/Cargo.toml --test boundary -- --ignored --nocapture  # 2^10 smoke, one run
cargo test --manifest-path difftest/Cargo.toml --test diff -- --ignored --nocapture      # 2^15, about 37 s

# Coverage-guided fuzzing of the parser (from fuzz/, nightly; also needs the address-sanitizer runtime)
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```

The fuzz target lives in `fuzz/` and is excluded from the workspace, so it never runs with the
suite. `fuzz/corpus/parse/honest-2^3` is a seed produced by
`cargo test --test properties write_fuzz_seed -- --ignored`, and is regenerated after a
wire-format change -- a stale seed is the first thing the harness would reject, since it asserts that
the verdict agrees with provenance (only that one byte string may be accepted). The other 49 corpus
entries are the minimized output of the 2026-12-06 (UTC+8) campaign (see the audit): they parse or are
rejected, none of them is accepted, and they are what makes a future run start from coverage
instead of from one seed. On the Windows host the link step fails without LLVM's ASAN runtime
(`LNK1104: clang_rt.asan_dynamic_runtime_thunk`); the target runs under WSL or a Linux host, where
`cargo +nightly fuzz run parse` needs no extra flags. The 2026-12-06 (UTC+8) campaign was WSL Ubuntu 22.04
(nightly, cargo-fuzz 0.13.2, ASAN): 864,031 executions in 121 s, no crash, timeout or OOM.

## Module -> paper map

Every module that implements part of the paper carries a `PAPER_REF` constant naming its section and printed page; the exceptions are the crate's own error taxonomy (`errors`) and the test-only modules (`field_legacy`, `test_support`).

| Module                                   | Paper location                                                   |
| ---------------------------------------- | ---------------------------------------------------------------- |
| `field`                                  | §2.1 (p. 8); library choice in §9 (p. 31)                        |
| `group`                                  | §2.4 (pp. 11-12); the ristretto255 group in §9 (p. 31)          |
| `transcript`                             | §5.2 closing paragraph (p. 22), §8 (p. 31)                       |
| `sumcheck` (incl. the round polynomials) | §3 (pp. 12-15), Figure 3 (p. 13), §5.1 steps 5 and 11 (p. 20)    |
| `mle`                                    | §2.3 (p. 10), §7.2.3 optimisation 4 (p. 30)                      |
| `r1cs`                                   | Definition 2.1 (p. 8), §5.1 step 16 (p. 20)                      |
| `encoding`                               | Theorem 4.1 (p. 16), §4, Lemma 5.1 (p. 19)                       |
| `protocol`                               | §5.1 (pp. 18-21), §5.2 (p. 22), §8 (p. 31)                       |
| `proof`                                  | §5.1 (pp. 20-21), §5.2 (p. 22) -- the object and its byte format |
| `errors`                                 | —                                                                |
| `pcs/{toy,hyrax}`                        | Definition 2.11 (pp. 11-12), §2.4, [103] Hyrax                 |

Page numbers are the printed page footers of the ePrint PDF (40 pages). Two anchors worth noting
because they are easy to get wrong: Lemma A.1 (and with it the `(6 log m + 1)/|F|` bound) is on
**p. 40**, and the protocol steps 5-17 are on **p. 20**.

The layout is deliberately smaller than upstream: `sparse_mlpoly` and
`product_tree` (2,153 lines together) are §7 only and are not mirrored, and `timer`, `math`,
`random` are covered by std / `rand`. The former `unipoly` is folded into `sumcheck`, and
`r1csproof` + `nizk` are merged into `protocol` -- with the proof object and its byte format
split out into `proof`, since neither line of it is protocol logic.

## Documentation

- `docs/scope.md` — scope, explicit non-goals, dependency policy, **what is ours versus what
  the library provides**, and the stop-loss lines
- `docs/acceptance.md` — four acceptance layers, numeric thresholds, and the provenance rule every
  published number has to satisfy
- `docs/zk-gap.md` — three leakage points, two insertion points
- `docs/divergences.md` — where the implementation deliberately differs from the paper, and what
  replaces the property the paper got for free
- `docs/notes/` — one page per pitfall, indexed in `docs/notes/README.md`

## Dependency policy (summary)

The main crate depends on exactly three crates, all on the allowed list: `curve25519-dalek`
(field + group), `rand` (RNG) and `sha3` (the transcript's hash). **Forbidden** in the main crate:
any crate that already implements sum-check or an R1CS proof system. The upstream implementation
used for differential testing lives in the separate `difftest/` crate (pinned to `d62b961`).

## Acknowledgments

The implementation, its notes and its audits were drafted with the assistance of the Hermes agent framework (running DeepSeek models); every design decision and published number was verified by the author, except the fuzz and mutation tooling (`fuzz/` and `scripts/mutate.py`), which was produced by the AI agent without manual review and the 4×64 Montgomery arithmetic in field.rs, which the author has not hand-reviewed — it is checked by differential tests against the legacy implementation.

## License

MIT. See `LICENSE`.

# Q&A with a Friend

> 本文为双语：中文在前，英文在后。This document is bilingual: the Chinese version comes first, the English version follows below.

这是一位懂零知识证明的朋友对本工程提出的五个问题，以及作者的回答。回答经语言整理：语句经过润色，原意未变。
A friend with a zero-knowledge background asked these five questions about this crate, and the author answered them. The answers' wording has been polished; the meaning is unchanged.

## 问题与回答 / Questions and Answers

### 1. 实现了原论文的哪些部分，哪些还没有实现 / Which parts of the paper are implemented, and which are not

简单来说，就是第 6 章之前的主体部分：第 4 章的 R1CS 编码、第 5 章的协议与 Fiat–Shamir 变换（sumcheck 是协议的引擎）；第 6 章的计算承诺（以及随之而来的次线性验证）、第 7 章的 SPARK、第 8 章的零知识变换都还没有实现。

In short, the main body before chapter 6: the R1CS encoding of §4, and the protocol with its Fiat–Shamir transform of §5 (sumcheck is the engine of the protocol). Not implemented: the computation commitments of §6 (with the sub-linear verification they bring), SPARK of §7, and the zero-knowledge transform of §8.

### 2. 与原协议相比，主要做了哪些修改？为什么这样修改？对协议的正确性和安全性有什么影响？ / Compared with the original protocol, what are the main modifications, why make them, and how do they affect correctness and security

最主要的修改在原论文第 20 页协议框的第 1 步和第 15 步。原论文假设见证 w 只占完整向量的一半（|w| ≤ m/2），我担心这会把之后测试要用的电路限制住，于是把第 1 步改成承诺整个向量。一开始我以为这样就能绕过限制，结果付出了意想不到的代价：改动之后，v_Z 不再由验证者用公开的 (io, 1) 自己算出，验证者做完承诺在 r_y 处的求值证明后，无法确定被承诺向量的 (io, 1) 部分是否就是声称的值，于是只能再做一次求值证明来确认。多出来的这一次求值证明，加上从"承诺见证 w"到"承诺完整向量"的改变，使开销上升；而且限制并没有消失，只是从 w 转移到了 (io, 1) 上——这个限制就是要求该部分的长度是 2 的幂。

不过这个改动也有一个意想不到的收获。按原论文，某些长度的 w 需要填充大量 0，使总长正好是 w 的两倍且是 2 的幂：比如 w = 2^20 − 2、|io, 1| = 2 时，依原论文要填到总长 2^21，按修改后的协议则不需要填充。对照工程（microsoft/Spartan）在这个情形下就需要填充大量 0，README 的 boundary 表记录了这个对比。但很遗憾：即使我方的总长只有对方一半，在大规模电路的测试中，时间开销也没有领先，甚至开销反而比对方大。

The main modification sits in steps 1 and 15 of the protocol box on printed page 20 of the paper. The paper assumes the witness w takes up only half of the full vector (|w| ≤ m/2). I worried that would constrain the circuits my tests could use, so I changed step 1 to commit to the whole vector. I first thought this would get around the restriction; instead it cost something I did not expect. After the change, v_Z is no longer computed by the verifier itself from the public (io, 1); once the verifier has checked the commitment's evaluation proof at r_y, it still cannot tell whether the (io, 1) part of the committed vector is what was claimed, so it has to run one more evaluation proof to confirm it. That extra evaluation proof, plus the change from committing to w to committing to the whole vector, raises the cost; and the restriction did not disappear — it moved from w onto (io, 1), namely that this part's length must be a power of two.

The change also brought one unexpected gain. In the paper's layout, some lengths of w need heavy zero-padding so the total is exactly twice w and a power of two: with w = 2^20 − 2 and |io, 1| = 2, the paper's layout pads up to a total of 2^21, while the modified protocol needs no padding. The reference implementation (microsoft/Spartan) does need that padding in this case, and the README's boundary table records the comparison. Unfortunately, even with my total only half of theirs, the large-scale timing does not lead — in fact my cost ends up larger than theirs.

### 3. 你认为项目目前还有哪些没有解决的理论问题？ / What unresolved theoretical problems remain

就项目本身来看，我没有什么未解决的理论问题；但这个工程还不是一个完成品，因为它只实现了论文的部分理论。

Taken on its own, the project leaves me with no unresolved theoretical problems; but it is not a finished product, since it implements only part of the paper's theory.

### 4. 在这个过程中，哪些是你自己推导和设计的，哪些主要借助了 AI 工具？ / Which parts did you derive and design yourself, and which relied mainly on AI tools

代码由 Agent 编写；我的工作是大方向的把控和对代码的人工审核。与原论文的那个分歧——承诺整个向量而不是见证——就是我要求的；我还提出过包括注释措辞和变量命名在内的修改意见（修改记录见 https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/tree/master/docs/notes ）。但我并不是强行要求 Agent 按我的意见改：如果它能给出适当的理由，我也会接受。

工程的大部分代码都经过了我的人工审核，例外有两处。一是新的 field.rs（4×64 Montgomery 域运算实现）：我对 Montgomery 算法的底层理论还不够了解，所以还没完成对它的人工审核。二是 fuzz 测试与 scripts/mutate.py：因为我不懂 Python，这部分完全由 Agent 给出。

The code was written by the Agent; my work was the overall direction and the manual review of the code. The divergence from the paper — committing to the whole vector rather than the witness — was my requirement; I also proposed edits including comment wording and variable naming (the record is under https://github.com/Anonymous-svg538/Spartan-Commits-the-Full-Vector/tree/master/docs/notes ). But I did not force the Agent to follow my suggestions: when it could give a good reason, I accepted its version.

Most of the code went through my manual review, with two exceptions. One is the new field.rs (the 4×64 Montgomery arithmetic): I do not yet understand the underlying theory of Montgomery algorithms well enough, so I have not finished reviewing it by hand. The other is the fuzz testing together with scripts/mutate.py: since I do not know Python, that part was produced entirely by the Agent.

### 5. 有没有你目前最困惑的具体问题 / Is there a specific problem you are most puzzled by right now

我的困惑主要有两方面。

一方面：为什么我的工程的时间开销比对照工程（microsoft/Spartan）大那么多，即使已经做了一些优化？

我在 README 里列过一些因素，但还是怀疑有别的因素——差距实在太大，我怀疑那些因素是否足以造成这样的差距。按理说对照工程是零知识的，达成零知识通常要付出额外开销，应该更慢才对；可 difftest 的 2^20 档显示，对照工程的**证明者**明显更快（本侧 4,162 vs 上游 3,258 ms，约 1.3×）——验证者倒是反过来的（本侧 222 vs 326 ms）。把 boundary 表的 2^10 档（本侧更快，7 vs 12 ms）和 2^18 档（基本打平，994 vs 875 ms）放在一起看，差距似乎随电路规模上升而拉大。更何况我用于对照的还不是完整版本——它也没有实现原论文第六节的计算承诺（达成次线性验证的那部分）——却仍然比我这边快。

另一方面：攻击者面对这类协议会采取什么策略？

我的工程里有一些模拟攻击者的测试，但这些模拟攻击者都不讲究策略，基本只是篡改证明里的某些信息。相比之下，有些论文给出了很巧妙的攻击策略和对应的防御。比如 Poseidon2 那篇论文（"Poseidon2: A Faster Version of the Poseidon Hash Function"）对初版哈希的一处改进，就是在置换开头额外加一层线性层，用来防御一种代数攻击：攻击者可以精心构造，使前两层非线性层被整个跳过，从而得到更低次数的方程组。这种"精心构造"正是我工程里那些模拟攻击者所没有的——它不靠篡改现成的东西，而靠设计一条绕过防御的路径。

My confusion has two parts.

First: why is my implementation so much slower than the reference (microsoft/Spartan), even after the optimizations I made?

I listed some factors in the README, but I suspect there are others — the gap is so large that I doubt those factors suffice to explain it. The reference is zero-knowledge, and zero knowledge normally costs extra, so it should be slower if anything. Yet the difftest row at 2^20 shows the reference's **prover** clearly faster (mine 4,162 vs upstream 3,258 ms, about 1.3×) — the verifier is the other way round (mine 222 vs 326 ms). Placed next to the boundary table's 2^10 row (mine faster, 7 vs 12 ms) and 2^18 row (about even, 994 vs 875 ms), the gap seems to widen as the circuit grows. On top of that, the version I compare against is not even the full one — it does not implement the paper's §6 computation commitments (the part that achieves sub-linear verification) — and it is still faster than mine.

Second: what strategies would an adversary use against a protocol like this?

My crate has tests that simulate attackers, but none of those simulated attackers is strategic — they mostly just tamper with fields of the proof. Some papers, by contrast, describe quite clever attack strategies together with their defenses. For example, the Poseidon2 paper ("Poseidon2: A Faster Version of the Poseidon Hash Function") improves on the original hash in part by adding one extra linear layer at the start of the permutation, to defend against an algebraic attack in which the adversary can craft its input so that the first two nonlinear layers are skipped entirely, yielding an equation system of lower degree. That kind of crafting is exactly what my simulated attackers lack — they do not tamper with what exists; they design a path around the defenses.

# The Status line names the done part

The Status section opened with "Done" and contrasted its checkable claims with a "green
badge". Both were wrong for a first-time reader: nothing says *which* part of the paper is
done, and the badge figure only makes sense to someone who already thought about CI status
markers.

The opener now reads, in both versions:

- 本工程实现了论文的一部分理论（基础协议，定理 5.1），论文其余部分留待将来实现。以下条目以陌生人可亲自核对的陈述形式呈现：
- This crate implements part of the paper's theory (the base protocol, Theorem 5.1); the
  rest of the paper is future work. The entries below are claims a stranger can check:

The "claims a stranger can check" point stays -- it is what the four bullets actually are --
the badge contrast is gone.

Files touched: `README.md` (both versions), `docs/notes/README.md`, `SPARTAN_PLAN.md` §6.

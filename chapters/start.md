# Start here

These notes teach [Velleman’s third edition](https://assets.cambridge.org/97811084/24189/frontmatter/9781108424189_frontmatter.pdf) on their own: each chapter gives the definitions, proof strategies, fully written model proofs, exam traps and practice problems with complete solutions. The original book remains the source for its own exercise statements and selected solutions. This companion has different proof examples and exam checks.

## From solving problems to writing proofs

Start by naming the domain and separating the givens from the goal. With a conditional, accept the antecedent while proving the consequent. With a universal claim, choose an arbitrary element and resist smuggling in some property that holds only for your favorite example. To show uniqueness, first prove an object exists, then show any two candidates coincide. If you know what you need to show but not how to start, use the [proof-technique review](techniques.md).

## Lab: reachability is a least closure

Let the edges of a directed graph be a relation. We want the smallest relation that contains the edges and is reflexive and transitive. Call two vertices reachable if there is a finite walk from the first to the second. The zero-edge walk gives reflexivity, one-edge walks include the original relation, and concatenation gives transitivity. For minimality, take any reflexive and transitive relation containing the edges. Induct on walk length. The empty walk belongs by reflexivity. For a longer walk, the prefix belongs by the induction hypothesis, the last edge belongs by assumption, and transitivity combines them. Thus every such relation contains reachability.

![In a four-vertex graph, 0 leads to 1, 1 and 2 form a cycle, and 3 is isolated.](../assets/closure.svg)

A queue per start vertex implements this definition. Every discovered vertex is reachable: either it is the start or it was found by extending a walk by one edge. Conversely, induct on the length of a walk: when its penultimate vertex is processed, the last edge is inspected. A vertex is added to the queue at most once, so finite graphs terminate. In the diagram vertex 0 reaches {0,1,2}, vertices 1 and 2 each reach {1,2}, and vertex 3 reaches only itself. That makes eight ordered pairs.

- [Python implementation and tests](../labs/closure.py)
- [Rust implementation and tests](../labs/closure.rs)

## Check yourself

What changes if you exclude length-zero walks? A vertex on a cycle may still reach itself; an isolated vertex no longer does. So the result is transitive, but not necessarily reflexive. Use an isolated vertex as the smallest counterexample.

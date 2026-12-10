# Choose a proof technique

Start with the outer shape of the goal. The method should expose what you must construct or rule out, not merely restate the claim with different words.

## A direct argument: work forward from usable hypotheses

**Goal.** If n is divisible by 6, then n² is divisible by 12.

**Move.** Write n=6k for an integer k. Then n²=36k²=12(3k²); the expression in parentheses is the required integer witness. Use a direct proof here because the premise already supplies a representation adapted to divisibility.

## Contrapositive: follow the easier direction

**Goal.** For integers x and y, if xy is odd then both factors are odd.

**Move.** Negate the conclusion: at least one factor is even. Write that factor as 2k. The product is then twice an integer, so it is not odd. You proved the contrapositive, not the converse. Keep those directions separate when a statement only has one implication.

## Cases: partition all permitted inputs

**Goal.** For any integer n, n(n+1) is even.

**Move.** Either n is even, contributing a factor of two, or n is odd, making n+1 even and contributing that factor instead. The cases need not always be disjoint, but they must cover the domain. Proving the second case only for positive odd n would leave negative inputs uncovered.

## Existence and uniqueness: give evidence and then constrain all alternatives

**Goal.** There is exactly one integer solution to 3x+2=14.

**Move.** Exhibit x=4 and substitute. Then assume an arbitrary integer y solves the equation and subtract 2 to get 3y=12, hence y=4. A computed candidate only establishes existence after checking it, and uniqueness needs an argument about *every* solution.

## Induction: prove extension under a precise hypothesis

**Goal.** For every natural n, 1+3+…+(2n−1)=n², with the n=0 sum empty.

**Move.** The empty sum is zero. If the n-term sum is n², append the next term 2n+1; the result is (n+1)². State which quantity has n terms before selecting the new summand. Verifying the first few examples does not establish the extension.

## Disproof: match the counterexample to the failing quantifier

**Claim.** Every subset of a countably infinite set is countably infinite.

**Move.** Take {0} as a subset of the naturals. It has one member, so it is not countably infinite. This does not refute the related claim that such a subset is *at most countable*. A useful counterexample meets all premises while falsifying the exact conclusion.

## Quick diagnostic

- **Two inclusions or one?** For set equality, prove both directions unless a previously established equivalence already supplies both.
- **A witness or a rule?** To show ∀x∃y P(x,y), build y from arbitrary x as needed. Do not silently require the same y for all x.
- **A theorem or an example?** Check that introduced names are arbitrary where generality matters, that any discarded cases are impossible for a stated reason, and that the proof ends at the original goal.

# Appendix B. Condense mutually reachable vertices

A strongly connected component is a maximal set whose vertices can reach one another by directed paths. Forming one vertex per component and retaining cross-component edges yields a DAG: a cycle among the components would make them mutually reachable and therefore one component.

## Worked check

A sorting puzzle has arrows a→b, b→a, b→c, c→d and d→c. Its components are {a,b} and {c,d}, with one condensation edge from the former to the latter. A search that reaches the latter cannot go back. A component can contain a loop that a policy must account for, but components of the full transition graph do not by themselves describe behavior under a fixed policy: recompute using only that policy’s selected actions and modeled outcomes.

## Check your understanding

What does adding d→a do? **Answer:** It merges all four vertices into a single component because a path already exists in the other direction.

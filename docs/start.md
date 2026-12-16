# Start here

A plan is a prediction; an actor has to decide what to do after seeing what actually happened. Start with [the architecture](01.md), then compare [refinement](03.md), [time](04.md), [nondeterministic outcomes](05.md), and [probabilistic outcomes](06.md). Use [monitoring](07.md) to decide when a prediction is no longer a good basis for the next move.

![Inspection outcomes: ready, waiting, permanent fault](../diagrams/policy.svg)

## Fair retry lab

A paper label inspection returns ready or waiting. If the modeled outcomes are fair, retrying succeeds eventually. If the same outcome can recur indefinitely, retrying does not guarantee success.

- [Python example](../examples/python/fair_inspection.py)
- [Rust example](../examples/rust/fair_inspection.rs)

## Fault and fallback lab

Adding an absorbing fault defeats the fairness argument. A separately modeled paper fallback with ready as its only outcome restores a strong guarantee. This is a property of the toy transition table, not a calibration for a real system.

[Run the tests](../labs/README.md) · [Review questions](review.md)

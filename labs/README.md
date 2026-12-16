# Strong versus fair policies

Run from the root:

```sh
python3 examples/python/fair_inspection.py
python3 examples/python/fair_inspection.py --test
rustc --edition=2021 -D warnings examples/rust/fair_inspection.rs -o /tmp/apa-lab
/tmp/apa-lab
/tmp/apa-lab --test
rustc --edition=2021 -D warnings --test examples/rust/fair_inspection.rs -o /tmp/apa-test
/tmp/apa-test
```

Strong convergence admits a state only when some enabled action has all of its outcomes in the previous winning set. Fair convergence can accept cycles: within a candidate set it finds states with an enabled action staying inside that set and with an outcome progressing toward what has already reached the goal. Iteratively remove unsupported states.

For comparison, an independent oracle enumerates deterministic memoryless policies. It rejects reachable dead ends, then checks for reachable non-goal cycles for strong policies and for a path to the goal from every reachable state for fair policies. The experiment covers 4,096 small transition tables and two start states per table. Outcome fairness is an explicit premise, not established by testing.

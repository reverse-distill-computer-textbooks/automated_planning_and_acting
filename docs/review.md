# Synthesis questions

## What is missing from a symbolic action name?

It may state what transition to expect without telling an actor how to implement it, how to test whether it worked, or when to reconsider. Keep these responsibilities explicit. A paper plan can say “verify label”; the classroom actor still needs a result it can observe.

## What does a successful prediction prove?

At most that the model and observations supported that case. Another execution can start from a different state or encounter an outcome absent from the model. A monitor needs a rule for detecting this mismatch and deciding which assumptions to revisit.

## Is a fair cyclic policy a deadline guarantee?

No. A fairness premise can rule out repeating the same inconclusive outcome forever without ruling out arbitrarily many such outcomes. Use a strong guarantee for success under every outcome; add explicit time constraints if a known bound is required.

## Why separate refinements from state transitions?

Two methods can realize the same abstract task through different steps or prerequisites. A method organizes an execution; the transition model states how that execution changes the modeled state. A failure of one method need not invalidate the task.

## Can a lower expected cost hide a worse outcome?

Yes. Expected cost averages over an assumed distribution. Compare error costs, reachability, risk and deadline requirements separately. An expected-cost winner need not be a safe choice for every outcome.

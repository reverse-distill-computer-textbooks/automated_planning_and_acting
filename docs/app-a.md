# Appendix A. Search under outcomes and subgoals

## A.1 Explore transitions with multiple possible outcomes

A state and a chosen move can lead to several successors. For a card-turning toy, if a move can reveal either of two marks, visiting a favorable one establishes possibility, not a strategy that always wins. Keep the objective explicit, including whether cycles are allowed and under what progress assumption.

## A.2 Alternate decision nodes with outcome or obligation nodes

At an OR node one admissible option suffices; at an AND node the search must deal with every required child. With a card you can first inspect its label or choose a different task (OR); if inspecting can reveal red or blue, the chosen inspection method must specify what follows in both cases (AND). For an acyclic search this meaning supports recursive evaluation. For a cyclic graph, give recursion explicit progress semantics before caching results.

## Check your understanding

If an AND node has one safe child and another with no legal exit to the goal, is it solved? **Answer:** Not under a requirement to handle all children.

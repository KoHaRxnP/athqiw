# Unit Identity

## Overview

Unit identity describes when two references designate the same Unit and how distinct Units may be compared.

The following relations answer different questions and must remain separate:

- Nominal Identity: whether two references designate the same Unit declaration.
- Structural Equivalence: whether two Units have equivalent normalized structures.
- Behavioral Equivalence: whether two Units exhibit equivalent behavior under a specified observation model.
- Inclusion: whether one Unit provides the structure required by another Unit.

Structural equivalence, behavioral equivalence, and inclusion do not by themselves establish nominal identity.

This document describes semantic relations. It does not define Athqiw syntax for declaring, aliasing, or comparing Units.

## Nominal Identity

Two references have the same nominal identity if they resolve to the same Unit declaration.

Two references have different nominal identities if they resolve to different Unit declarations, even when those declarations have identical names or equivalent structures.

Whether Athqiw will support aliases, and how aliases affect declaration identity, remains unspecified. No alias syntax or declaration syntax is defined by this document.

## Structural Equivalence

Two Units are structurally equivalent when their normalized structural descriptions are equivalent under the comparison rules defined by Athqiw.

The structural description may include:

- Unit Rules required by the Unit.
- Unit Rules implemented by the Unit.
- Operation signatures.
- Generic parameters and their constraints.
- Associated Units and other structural relationships.
- Any additional elements that the language specification declares relevant to structural comparison.

The exact normalization and comparison rules have not yet been specified. In particular, the language must decide whether required Rules and implemented Rules are compared separately or contribute to one normalized structure.

For a simplified illustration, suppose the complete relevant structures of four abstract Units are:

$$
\begin{aligned}
\operatorname{Rules}(A) &= \{\mathrm{Add}, \mathrm{Subtract}\} \\
\operatorname{Rules}(B) &= \{\mathrm{Add}, \mathrm{Subtract}\} \\
\operatorname{Rules}(C) &= \{\mathrm{Add}, \mathrm{Subtract}, \mathrm{Multiply}, \mathrm{Divide}\} \\
\operatorname{Rules}(D) &= \{\mathrm{Add}, \mathrm{Subtract}\}
\end{aligned}
$$

Under this simplified model, A, B, and D have equivalent Rule sets. This alone does not establish that their complete Unit structures are equivalent: signatures, constraints, associated Units, and other relevant structure must also match.

Structural equivalence does not establish behavioral equivalence. Implementations may satisfy equivalent structural contracts while producing different observable results.

## Behavioral Equivalence

Two Units are behaviorally equivalent only relative to a defined observation model.

The observation model must specify which operations, inputs, outputs, effects, failures, state changes, and other observable properties are relevant. Without such a model, the phrase "same behavior" is underspecified.

Athqiw must not infer behavioral equivalence solely from matching Unit Rules or signatures.

Behavioral equivalence is not assumed to be decidable at compile time for arbitrary implementations. It may require proofs under a specified logic, restricted semantics, testing, or other verification techniques. General behavioral equivalence may be undecidable.

## Inclusion

Inclusion is a directional structural relationship. A Unit includes another Unit's required structure when it provides every required element, subject to compatible signatures and constraints.

For a simplified model based only on Rule sets, if C provides the following Rules and D requires the following Rules:

$$
\begin{aligned}
\operatorname{Provided}(C) &= \{\mathrm{Add}, \mathrm{Subtract}, \mathrm{Multiply}, \mathrm{Divide}\} \\
\operatorname{Required}(D) &= \{\mathrm{Add}, \mathrm{Subtract}\}
\end{aligned}
$$

then the simplified inclusion condition is:

$$
\operatorname{Required}(D) \subseteq \operatorname{Provided}(C)
$$

This set relation is illustrative, not a complete definition of Unit inclusion. The final relation must account for Rule signatures, generic arguments, constraints, and any variance or compatibility rules defined by Athqiw.

Inclusion does not imply nominal identity or structural equivalence. The reverse inclusion does not follow automatically.

## Static Judgment

Nominal identity can be determined by resolving Unit declaration identities.

Structural equivalence and inclusion can be checked statically only when their comparison rules are sufficiently defined, decidable, and all required information is available.

Behavioral equivalence is a separate question. The compiler must not claim that arbitrary implementations are behaviorally equivalent merely because it can inspect their declarations.

The language specification must define how each judgment is represented and exposed to users. This document does not introduce generic expressions such as `Inclusion<C, D>` as Athqiw syntax.

## Open Questions

- Which parts of a Unit definition contribute to its structural identity?
- Are inherited Rules included directly in the normalized structure?
- Are required Rules and implemented Rules compared separately?
- How are generic Rule parameters and constraints compared?
- Which observation model, if any, will Athqiw standardize for behavioral equivalence?
- Can users provide proofs of behavioral equivalence, and what proof system will validate them?
- Will Athqiw support aliases, and if so, how will they interact with nominal identity?

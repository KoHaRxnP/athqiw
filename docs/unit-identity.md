# Unit Identity

## Overview

Unit identity describes when two references designate the same Unit and how different Units may be compared.

The following relations must remain distinct:

- Nominal Identity: two references designate the same declared Unit identity.
- Structural Equivalence: two Units have the same relevant declared structure.
- Behavioral Equivalence: two Units behave equivalently under a specified observation model.
- Inclusion: one Unit provides at least the structure required by another Unit.

These relations answer different questions. Structural or behavioral similarity does not, by itself, make two Units identical.

## Nominal Identity

Two Unit references are nominally identical when they resolve to the same Unit declaration identity.

A matching name alone is not sufficient if the names resolve to different declarations. Conversely, aliases may refer to the same declaration and therefore denote the same Unit.

For example:

```text
MeterA = declaration #1
MeterB = alias of declaration #1
MeterC = separate declaration #2
```

In this example, MeterA and MeterB have the same nominal identity. MeterC does not, even if its definition happens to have the same structure.

## Structural Equivalence

Two Units are structurally equivalent when their normalized structural descriptions match under the comparison rules defined by Athqiw.

At minimum, structural comparison must consider the Unit Rules required or implemented by each Unit. A complete definition must also specify how operation signatures, generic parameters, constraints, associated types or Units, and rule-level requirements are normalized and compared.

For example, assuming the listed Rule sets are the complete structural descriptions:

$$
\begin{aligned}
A &= \{\mathrm{Add}, \mathrm{Subtract}\} \\
B &= \{\mathrm{Add}, \mathrm{Subtract}\} \\
C &= \{\mathrm{Add}, \mathrm{Subtract}, \mathrm{Multiply}, \mathrm{Divide}\} \\
D &= \{\mathrm{Add}, \mathrm{Subtract}\}
\end{aligned}
$$

A and B are structurally equivalent under this simplified model. C and D are not structurally equivalent.

This example does not establish behavioral equivalence. Two implementations may satisfy the same structural contract while producing different results.

## Behavioral Equivalence

Two Units are behaviorally equivalent only relative to a defined observation model.

The observation model must specify which operations, inputs, outputs, effects, failures, state changes, and other observable properties are relevant. Without such a model, the phrase "same behavior" is underspecified.

Behavioral equivalence is not assumed to be decidable at compile time for arbitrary implementations. The compiler may verify structural properties statically, while behavioral equivalence may require proofs, restricted semantics, testing, or may remain undecidable in the general case.

Athqiw must not infer behavioral equivalence solely from matching Rule sets.

## Inclusion

The notation `Inclusion<C, D>` means that C includes the structure required by D.

Under this convention, the required structure of D is a subset of the structure provided by C:

$$
D_{\mathrm{required}} \subseteq C_{\mathrm{provided}}
$$

For the simplified example:

$$
\begin{aligned}
C &= \{\mathrm{Add}, \mathrm{Subtract}, \mathrm{Multiply}, \mathrm{Divide}\} \\
D &= \{\mathrm{Add}, \mathrm{Subtract}\}
\end{aligned}
$$

C includes D. C may satisfy a requirement for D, subject to compatible signatures and constraints.

Inclusion is directional. `Inclusion<C, D>` does not imply `Inclusion<D, C>`.

The rule-set example is illustrative only. The final inclusion relation must account for Rule signatures, generic arguments, constraints, and any variance or compatibility rules defined by Athqiw.

## Static Judgment

Nominal identity can be checked by resolving declaration identities. Structural equivalence and inclusion can be checked statically when their structural comparison rules are decidable and all required information is available.

Behavioral equivalence is different. The compiler must not claim that arbitrary implementations are behaviorally equivalent merely because it can inspect their declarations.

The compiler's judgment should therefore identify which relation it has established:

```text
NominalIdentity<A, B>
StructuralEquivalence<A, B>
BehavioralEquivalence<A, B>
Inclusion<C, D>
```

These names describe semantic relations, not finalized Athqiw syntax.

## Open Questions

- Which parts of a Unit definition contribute to its structural identity?
- Are inherited Rules included directly in the normalized structure?
- How are generic Rule parameters and constraints compared?
- Which observation model, if any, will Athqiw standardize for behavioral equivalence?
- Can users provide proofs of behavioral equivalence, and what proof system will validate them?

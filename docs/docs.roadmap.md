# Documenting Roadmap

Phase 1: Fundamental Definition of a Unit

- Unit Ontology
  - What is a Unit?
  - Is a Unit a type of Type?
  - Are Type and Unit in an inclusion relationship, or are they distinct concepts?
  - Does a Unit define not only the classification of values, but also their meaning, structure, capabilities, and constraints?
- Unit Identity
  - Conditions under which two Units are considered identical.
  - Can Units with different names be the same Unit?
  - Are Units with the same structure considered identical?
  - Can Unit identity be determined statically?
- Unit Ownership
  - Can a single object have multiple Units?
  - Is exactly one Unit always required?
  - Do inheritance, containment, and membership relationships exist among Units?
- Unit Semantics
  - The scope of meaning defined by a Unit.
  - Division of responsibilities between Units and Unit Rules.
  - The impact of changes to a Unit’s definition on existing values and functions.
- Unit Relationships
  - Equivalence, containment, compatibility, and dependencies between Units.
  - Can users define relationships between Units?

Phase 2: Unit Universe and Recursion

- Universe Level
  - The hierarchical structure of the Universe.
  - Methods for inferring Universe Levels.
  - Presence or absence of Universe Polymorphism.
  - Upper limits and constraints on Universe Levels.
- Unit Depth
  - Definition of Unit depth.
  - Independence from the Universe Level.
  - Definition of the lowest level.
  - Methods for inferring Unit Depth.
- Unit Self-Reference
  - Conditions under which a Unit refers to itself.
  - Difference between self-reference and circular definitions.
  - Consistency of self-descriptive Units.
- Recursive Unit Definition
  - Structural Recursion
  - Mutual Recursion
  - Rule Recursion
  - Definition Recursion
  - Delayed Recursion
  - Conditions under which recursion is permitted.
  - Methods for preventing infinite loops.
- Universe Consistency
  - How to handle cycles between universes.
  - How to avoid contradictions such as Girard’s Paradox.
  - The self-descriptiveness of Units and the consistency of logical systems.

Phase 3: Zero-Unit and Unit Information Management

- Zero-Unit Semantics
  - Is a Zero-Unit a type of Unit?
  - How is it distinguished from a state where no Unit exists?
  - Information possessed by the Zero-Unit itself.
- Origin
  - Definition of the original Unit.
  - Scope of Origin retention.
  - Handling cases where there are multiple Origins.
- Provenance
  - Provenance data model.
  - Scope of operation history retention.
  - Scope of transformation history retention.
  - Distinction between static and runtime information.
  - Method for synthesizing provenance.
- Information State
  - Preserved
  - Derived
  - Unknown
  - Rules for state transitions.
  - Methods for verifying state.
- Provenance Integrity
  - Can provenance be modified?
  - How is the provenance of external inputs handled?
  - Behavior when provenance is lost.

Phase 4：Unit Revocation and Reassignment

- Unit Revocation
  - The precise meaning of `:a`.
  - The precise meaning of `:(n)a`.
  - The precise meaning of `!:a`.
  - The relationship between Unit Depth and information content.
  - The scope of Revoke.
- Revocation Semantics
  - What is lost when a Unit is revoked.
  - What is retained.
  - Are the values themselves modified?
  - The implications of revoking multiple times.
- Unit Reassignment
  - The precise meaning of `#<Unit>(a)`.
  - The distinction between restoring the original Unit and assigning an arbitrary Unit.
  - Prerequisites for Conversion Rules.
  - Restoration conditions for Preserved, Derived, and Unknown.
- Unsafe Reassignment
  - Definition of Hazardous Operations.
  - How to isolate hazardous operations.
  - The necessity of runtime verification.
  - Behavior when an invalid restoration occurs.
- Reversibility
  - Reversibility of `Revoke` and `Reassignment`.
  - Definition of irreversible operations.
  - Measurement and classification of information loss.

Phase 5：Unit Rule System

- Rule Semantics
  - What a rule defines.
  - What a rule requires.
  - What a rule guarantees.
  - The difference between rule implementation and application.
- Rule Composition
  - How rules are composed.
  - Resolving conflicts between rules.
  - Rule dependencies.
  - Recursive composition of rules.
- Rule Inheritance
  - Should rule inheritance be allowed?
  - How to implement multiple rules.
  - Overriding rules.
- Rule Polymorphism
  - Generic rules.
  - Mechanisms equivalent to higher-kinded rules.
  - Inference of rule parameters.
- Rule Verification
  - Determining whether an implementation satisfies a Rule.
  - Static verification and runtime verification.
  - Is a proof of the Rule required?
- Rule Coherence
  - When there are multiple implementations for the same Unit.
  - Implicit Rule selection.
  - Resolving implementation ambiguity.

Phase 6：Unit Transformation and Composition

- Unit Transformation
  - Definition of a transformation.
  - Determining transformability.
  - Reversible and irreversible transformations.
  - Subtransformations.
  - Transformations involving information loss.
- Transformation Composition
  - Composition rules for transformations.
  - Conditions for composable transformations.
  - Provenance after composition.
- Unit Composition
  - The precise meaning of $A \otimes B = C$.
  - How to determine the resulting unit.
  - Rules required for composition.
  - Treatment of the associative and commutative laws of composition.
- Unit Decomposition
  - Decomposition of a composed unit.
  - Conditions for decomposability.
  - Provenance after decomposition.

Phase 7: Value and Computation Models

- Value Model
  - Primitive Value.
  - Composite Value.
  - Constant.
  - Variable.
  - Relationship between Units and Values.
- Function Model
  - Unit of the Function Itself.
  - Unit of Parameters.
  - Unit of Return Values.
  - Function Composition.
  - Higher-order Functions.
- Expression Model
  - Units of Expressions.
  - Expression Evaluation.
  - Expression Composition.
  - Unit Inference for Expressions.
- Statement Model
  - Conditionals.
  - Loops.
  - Blocks.
  - Return / Break / Continue.
  - Units of a statement.
- Evaluation Model
  - Eager / Lazy Evaluation.
  - Evaluation Order.
  - Side Effects.
  - Error Handling.
  - Termination.
- Memory Model
  - Ownership.
  - Borrowing.
  - Mutability.
  - Lifetime.
  - Allocation / Deallocation.

Phase 8：Relationship with Type Theory and Logical Systems

- Type-System Relationship
  - The relationship between types and units.
  - Definition of type checking.
  - Definition of unit checking.
  - Relationship with type inference.
- Dependent Types
  - Can a unit depend on a value?
  - Does a value affect the definition of a unit?
  - Presence or absence of dependent functions.
- Subtyping
  - Subtyping relationships between units.
  - Subtyping determination via unit rules.
- Proof System
  - Can the satisfaction of Unit Rules be proven?
  - Can the validity of Unit Transformations be proven?
  - Can the safety of Unit Reassignments be proven?
- Consistency
  - How to prevent logical contradictions.
  - Definition of type safety.
  - The necessity of normalizability.
  - Conditions for Progress and Preservation to hold.

Phase 9：Language Specifications and Implementation

- Lexical Grammar
- Complete Syntax Grammar
- Operator Precedence
- Name Resolution
- Scope
- Module System
- Import / Export
- Visibility
- Generic Syntax
- Error Diagnostics
- Standard Library
- Compiler Architecture
- Intermediate Representation
- Optimization
- Runtime
- Debugging
- Package Manager

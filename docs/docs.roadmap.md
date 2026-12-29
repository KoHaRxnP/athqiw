# Documenting Roadmap

This roadmap tracks the design questions that must be answered before Athqiw's language semantics and syntax can be considered complete. Items listed here are work areas, not finalized language features.

## Phase 1: Fundamental Definition of a Unit

- Unit Ontology
  - What is a Unit?
  - How does a Unit differ from a type?
  - Are Type and Unit related by inclusion, or are they distinct concepts?
  - Does a Unit define not only the classification of values, but also their meaning, structure, capabilities, and constraints?
- Unit Identity
  - Under what conditions are two Units nominally identical?
  - Can distinct Unit declarations have equivalent structures?
  - What is the relationship between structural equivalence and behavioral equivalence?
  - Can Unit identity and structural relationships be determined statically?
- Unit Ownership
  - Can a single entity have multiple directly associated Units?
  - Is exactly one directly associated Unit always required?
  - Do inheritance, containment, and classification relationships exist among Units?
- Unit Semantics
  - What is the scope of meaning defined by a Unit?
  - How are responsibilities divided between Units and Unit Rules?
  - How do changes to a Unit definition affect existing values and functions?
- Unit Relationships
  - What are equivalence, containment, compatibility, and dependency relationships between Units?
  - Can users define relationships between Units?

## Phase 2: Unit Universe and Recursion

- Universe Level
  - What is the hierarchy of Unit Universes?
  - How are Universe Levels inferred?
  - Is Universe Polymorphism supported?
  - What are the upper limits and constraints on Universe Levels?
- Unit Depth
  - What does Unit Depth measure?
  - How is Unit Depth independent of Universe Level?
  - What is the lowest defined Unit Depth?
  - How is Unit Depth inferred?
- Unit Self-Reference
  - Under what conditions can a Unit refer to itself?
  - What is the difference between self-reference and circular definitions?
  - How are self-descriptive Units kept consistent?
- Recursive Unit Definition
  - Structural Recursion.
  - Mutual Recursion.
  - Rule Recursion.
  - Definition Recursion.
  - Delayed Recursion.
  - Under what conditions is recursion permitted?
  - How are non-terminating or inconsistent definitions prevented?
- Universe Consistency
  - How are cycles between universes handled?
  - How is inconsistency, including paradoxes such as Girard's Paradox, avoided?
  - How can Units be self-descriptive without making the logical system inconsistent?

## Phase 3: Zero-Unit and Unit Information Management

- Zero-Unit Semantics
  - Is Zero-Unit a built-in Unit?
  - How is it distinguished from the absence of a Unit?
  - What information does Zero-Unit preserve?
  - Which entities may be directly associated with Zero-Unit?
- Origin
  - What is the original Unit?
  - How much Origin information is retained?
  - How are entities with multiple origins handled?
- Provenance
  - What is the provenance data model?
  - How much operation and transformation history is retained?
  - Which information is static and which is runtime information?
  - How is provenance synthesized?
- Information State
  - Preserved.
  - Derived.
  - Unknown.
  - What are the state-transition rules?
  - How is each state verified?
- Provenance Integrity
  - Can provenance be modified?
  - How is provenance for external inputs handled?
  - What happens when provenance is lost?

## Phase 4: Unit Revocation and Reassignment

- Unit Revocation
  - What are the exact semantics of the proposed `:a`, `:(n)a`, and `!:a` forms?
  - How does Unit Depth relate to retained information?
  - What is the scope of revocation?
- Revocation Semantics
  - What information is lost when a Unit is revoked?
  - What information is retained?
  - Are the underlying values modified?
  - What happens when revocation is applied repeatedly?
- Unit Reassignment
  - What are the exact semantics of the proposed `#<Unit>(a)` form?
  - How does restoring the original Unit differ from assigning an arbitrary Unit?
  - What prerequisites do conversion Rules impose?
  - What are the restoration conditions for Preserved, Derived, and Unknown?
- Unsafe Reassignment
  - What qualifies as an unsafe operation?
  - How are unsafe operations isolated?
  - When is runtime verification necessary?
  - What happens when restoration is invalid?
- Reversibility
  - Are revocation and reassignment reversible?
  - What makes an operation irreversible?
  - How is information loss measured and classified?

## Phase 5: Unit Rule System

- Rule Semantics
  - What does a Rule define?
  - What does a Rule require?
  - What does a Rule guarantee?
  - What is the difference between Rule implementation and Rule application?
- Rule Composition
  - How are Rules composed?
  - How are conflicts between Rules resolved?
  - How are Rule dependencies represented?
  - Is recursive Rule composition allowed?
- Rule Inheritance
  - Is Rule inheritance allowed?
  - How are multiple Rules implemented?
  - Can Rules be overridden?
- Rule Polymorphism
  - Are generic Rules supported?
  - Are higher-kinded Rule abstractions supported?
  - How are Rule parameters inferred?
- Rule Verification
  - How is Rule satisfaction determined?
  - Which properties are checked statically and which at runtime?
  - Is a proof of Rule satisfaction required?
- Rule Coherence
  - Can multiple implementations exist for the same Unit and Rule?
  - How are implicit Rule implementations selected?
  - How is ambiguity resolved?

## Phase 6: Unit Transformation and Composition

- Unit Transformation
  - What is a transformation?
  - How is transformability determined?
  - Which transformations are reversible or irreversible?
  - Are partial transformations supported?
  - How is information loss represented?
- Transformation Composition
  - What are the composition rules for transformations?
  - Under what conditions can transformations be composed?
  - How is provenance maintained after composition?
- Unit Composition
  - What is the precise meaning of the proposed mathematical relation $A \otimes B = C$?
  - How is the resulting Unit determined?
  - Which Rules are required for composition?
  - Are composition operations associative or commutative?
- Unit Decomposition
  - How can a composed Unit be decomposed?
  - Under what conditions is decomposition permitted?
  - How is provenance maintained after decomposition?

## Phase 7: Value and Computation Models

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

## Phase 8: Relationship with Type Theory and Logical Systems

- Type-System Relationship
  - What is the relationship between types and Units?
  - What is type checking?
  - What is Unit checking?
  - How do they relate to type inference?
- Dependent Types
  - Can a Unit depend on a value?
  - Can a value affect the definition of a Unit?
  - Are dependent functions supported?
- Subtyping
  - What are the subtyping relationships between Units?
  - Can subtyping be determined through Unit Rules?
- Proof System
  - Can satisfaction of Unit Rules be proven?
  - Can validity of Unit Transformations be proven?
  - Can safety of Unit Reassignments be proven?
- Consistency
  - How are logical contradictions prevented?
  - What is the definition of type safety?
  - Is normalizability required?
  - Under what conditions do Progress and Preservation hold?

## Phase 9: Language Specifications and Implementation

- Lexical Grammar.
- Complete Syntax Grammar.
- Operator Precedence.
- Name Resolution.
- Scope.
- Module System.
- Import / Export.
- Visibility.
- Generic Syntax.
- Error Diagnostics.
- Standard Library.
- Compiler Architecture.
- Intermediate Representation.
- Optimization.
- Runtime.
- Debugging.
- Package Manager.

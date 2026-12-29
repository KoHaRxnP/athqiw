# Unit Semantics

## Purpose

A Unit is a first-class semantic entity that describes how an entity is identified, interpreted, constrained, and allowed to participate in operations and transformations.

A Unit is not merely a label attached to a value. It participates in the rules that determine what an entity means within the language and which uses of that entity are valid.

This document defines the current proposed semantic model. It does not define final syntax or runtime representation.

## Entity and Unit

An entity is any element represented by Athqiw, including values, functions, expressions, statements, rules, and definitions.

Every entity has exactly one directly associated Unit. This does not mean that every entity shares the same Unit. The association identifies the semantic description applicable to that entity.

A Unit is itself an entity and therefore also has a Unit. The Unit assigned to a Unit definition belongs to the meta-level model described by Unit Universe. The exact universe-level rules are specified separately.

The current Zero-Unit proposal does not introduce an entity without a Unit. Instead, Zero-Unit is a special built-in Unit used as the directly associated Unit of primitive entities. The exact boundary between primitive entities and other entities remains to be specified.

Conceptually, the association can be represented as follows. This diagram is not Athqiw source syntax:

```text
Entity
  |
  +-- associated Unit
          |
          +-- semantic rules
          +-- constraints
          +-- transformation rules
```

The diagram describes semantic association, not object ownership or memory layout.

## What a Unit Determines

A Unit may contribute the following parts of an entity's semantics:

1. Identity: how the entity is identified and distinguished from other entities.
2. Interpretation: how the entity is understood in a language context.
3. Constraints: which states and uses are valid.
4. Capabilities: which operations the entity supports through implemented Unit Rules.
5. Transformation: which conversions or other semantic transformations are permitted.
6. Origin and provenance: information about where the entity came from and which transformations have been applied.

These responsibilities are related but are not interchangeable. For example, implementing an operation does not by itself establish that two Units have the same identity.

## Unit and Type

A conventional type system commonly classifies entities and constrains the operations that can be performed on them. Athqiw may express some of those responsibilities through Units and Unit Rules, but a Unit is intended to cover a broader semantic role.

In particular, a Unit can participate in identity, interpretation, constraints, transformation, and provenance. The Unit model is also intended to apply to language elements beyond runtime values, including rules and definitions.

This distinction is a design goal, not a claim that type theory cannot model these concepts. A sufficiently expressive type-theoretic system can encode many of the same structures. Athqiw's distinction must therefore be established by its unified semantics and language rules, rather than by the statement that every entity has a Unit alone.

A Unit must not be treated as a synonym for a type. A type-like classification may be represented by a Unit or by rules associated with a Unit, but the concepts remain distinct in the semantic model.

## Unit Definition and Unit Instance

A Unit definition describes a Unit: its identity, structure, implemented rules, constraints, and relationships to other Units.

An entity associated with that Unit is described by the definition, but it is not the definition itself.

The distinction is conceptual. A Unit definition specifies the Unit; entities may then be associated with that Unit. This description does not prescribe a source-level declaration form or a runtime object layout.

Whether Unit definitions and Unit instances require separate runtime representations is not specified here.

## Unit Rules

A Unit does not gain computational capabilities merely because of its name. Capabilities are introduced through Unit Rules and their implementations.

The following example uses the currently documented Athqiw Rule and Unit forms:

```athqiw
rule Add<R> {
    operation add(other: R) -> R
}

unit Integer {
    apply Add<Integer> {
        operation add(other: Integer) -> Integer {
            # ...
        }
    }
}
```

A Unit Rule describes a capability contract. An implementation supplies the behavior for a Unit. Requiring a Rule and implementing a Rule are separate relationships.

## Semantic Effect of Unit Changes

Changing the Unit associated with an entity is a semantic operation, not an ordinary metadata edit.

A reassignment must be justified by a valid conversion, a verification that the entity satisfies the target Unit's constraints, or an explicitly unsafe operation. The exact rules are described in Unit Reassignment.

Removing or reducing Unit information must not be confused with changing the entity's underlying representation. Unit Revocation, Zero-Unit, and provenance define how information is retained when Unit information is reduced.

Unit Universe and Unit Depth are separate design dimensions. A change in Unit Depth must not be described as automatically moving an entity between Universe levels.

## Design Invariants

The current proposed model adopts the following invariants:

- Every entity has exactly one directly associated Unit.
- A Unit is itself an entity and has a Unit.
- Zero-Unit is a special Unit, not the absence of a Unit.
- Under the current proposal, primitive entities directly use Zero-Unit as their associated Unit.
- A Unit definition is distinct from the entities it describes.
- A Unit does not gain operations implicitly from its name.
- Unit Rules define capability contracts and implementations provide their behavior.
- Unit reassignment and revocation are semantic operations and must follow explicit rules.
- Unit identity, structural equivalence, and behavioral equivalence are distinct relations.

## Open Questions

The following details remain open and must be specified before the semantics can be considered complete:

- Whether interpretation is fully determined by a Unit or may also depend on the surrounding language context.
- Whether a Unit can define constraints over mutable state and, if so, when those constraints are checked.
- How conflicting constraints or transformation rules are resolved.
- Whether Unit definitions are compile-time entities, runtime entities, or may be either.
- How Unit Universe levels interact with recursive Unit definitions.
- Which provenance information is mandatory and which information may be discarded.
- Which entities qualify as primitives and therefore directly use Zero-Unit.
- How primitive value categories such as Integer and Float relate to Unit definitions such as the documented `unit Integer` example, given that primitive entities are currently proposed to use Zero-Unit directly.

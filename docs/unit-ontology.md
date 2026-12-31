# Unit Ontology

## What Is a Unit?

A Unit is a first-class semantic entity in Athqiw. It describes the identity, interpretation, constraints, capabilities, and permitted transformations of an entity.

Examples such as `Meter`, `Second`, and `Integer` are names used for Units in the design examples. A Unit is not merely a label: its semantic role is defined by its structure and the Unit Rules and constraints associated with it.

Every entity in Athqiw has exactly one directly associated Unit. Different entities may be associated with different Units. A Unit is also an entity, so it has a Unit of its own. This recursive relationship is governed by Unit Universe.

See [Unit Semantics](unit-semantics.md) for the semantic model.

## Is a Unit a Type?

A Unit is not defined as a type in Athqiw. Unit and type are distinct concepts in the language's intended semantic model.

A type system commonly classifies entities and restricts the operations that may be performed on them. A Unit is intended to provide a wider semantic description, including identity, interpretation, constraints, capabilities, transformations, and provenance.

This does not mean that type theory is incapable of representing these concepts. The distinction is in the role assigned to Units by Athqiw: the same semantic framework is intended to apply to values and to language elements such as functions, expressions, statements, rules, and definitions.

A Unit must therefore not be understood as merely another name for a type. Type-like classifications may be expressed through Units and Unit Rules, but they do not exhaust the meaning of a Unit.

## Unit and Unit Definition

A Unit definition describes a Unit, including its identity, structure, rules, constraints, and relationships. An entity associated with a Unit is described by that definition; it is not the definition itself.

A Unit definition is also an entity and therefore has a Unit. The exact meta-level representation is part of the Unit Universe model.

## Unit Rules

A Unit does not receive computational capabilities implicitly from its name. Capabilities are introduced through Unit Rules and their implementations.

The following example uses the documented Rule and Unit forms:

```athqiw
rule Add<R> {
    operation add(other: R) -> R
}

unit Integer {
    apply Add<Integer> {
        operation add(other: Integer) -> Integer {
            #- ...
        }
    }
}
```

A Unit Rule describes a capability contract. An implementation provides the behavior for a Unit. Requiring a Rule and implementing a Rule are distinct relationships.

## Related Concepts

- [Unit Semantics](unit-semantics.md) defines the semantic responsibilities of a Unit.
- [Unit Identity](unit-identity.md) defines identity and comparison relations.
- [Unit Ownership](unit-ownership.md) describes the association between entities and Units, and the relationships among Units.
- [Unit Rule](unit-rule.md) describes capability contracts and implementations.

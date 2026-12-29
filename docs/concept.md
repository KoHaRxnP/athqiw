# Concept

Athqiw is a Unit-Centric Programming Language. Language entities such as values, functions, expressions, statements, rules, and definitions are described through a common semantic framework centered on Units.

## Unit

A Unit is a first-class semantic entity. Every entity in Athqiw has exactly one directly associated Unit, and a Unit is itself an entity that has a Unit.

This does not mean that all entities share one Unit or that every entity is itself a Unit. Rather, each entity is associated with a Unit that describes its identity, interpretation, constraints, capabilities, and permitted transformations.

A Unit is distinct from a type. Type-like classification is one possible responsibility represented through Units and Unit Rules, but it does not exhaust the semantic role of a Unit.

See [Unit Semantics](unit-semantics.md) and [Unit Ontology](unit-ontology.md) for details.

## Unit Universe

Unit associations are recursive: a Unit is an entity and therefore has a Unit of its own. Athqiw uses a hierarchy of universes to organize these meta-level relationships.

The intended model is inspired by universe hierarchies such as the one used by Lean 4. The following is a mathematical illustration of a hierarchy of successive universe levels, not Athqiw source syntax:

$$
\begin{aligned}
U_0 &:\ U_1 \\
U_1 &:\ U_2 \\
U_2 &:\ U_3
\end{aligned}
$$

The exact universe levels, constraints, and treatment of recursive definitions remain to be specified.

A distinction is made between an individual Unit and the Universe that contains it. Unit Universe levels must also remain distinct from Unit Depth, which is addressed separately in the design roadmap.

## Unit Definition

Users can define Units. A Unit definition describes the identity, structure, rules, constraints, and relationships of the Unit being defined.

A Unit definition is also an entity and therefore has a Unit. The relationship between Unit definitions, Unit instances, and universe levels must follow the Unit Semantics and Unit Universe models.

## Unit Rule

A Unit Rule defines a capability contract or constraint that may be required or implemented by a Unit. It plays a role similar to an interface or trait, but its exact semantics are defined by Athqiw.

The following examples use the currently documented Athqiw Rule and Unit forms:

```athqiw
rule Add<R> {
    operation add(other: R) -> R
}
```

A Unit does not gain computational capabilities implicitly from its name. It acquires capabilities through Unit Rule implementations.

```athqiw
unit Integer {
    apply Add<Integer> {
        operation add(other: Integer) -> Integer {
            # ...
        }
    }
}
```

A Rule requirement and a Rule implementation are separate relationships. See [Unit Rule](unit-rule.md).

# Unit Ownership

## Entity-to-Unit Association

Every entity has exactly one directly associated Unit.

Here, "ownership" means the semantic association between an entity and its Unit. It does not imply memory ownership, lifetime management, or exclusive resource ownership. Those concepts, if needed, belong to a separate model.

An entity cannot have multiple direct Units in a flat association. However, its associated Unit may itself be composite and contain multiple component Units.

The following is a conceptual diagram of this association, not Athqiw source syntax:

```text
Entity
  |
  +-- associated Unit: CompositeUnit
          |
          +-- Component Unit A
          +-- Component Unit B
          +-- Component Unit C
```

The entity still has one directly associated Unit: CompositeUnit. Its components describe the internal structure of that Unit; they are not additional direct Units of the entity.

Primitive entities also have exactly one associated Unit. Under the current Zero-Unit proposal, a primitive's directly associated Unit is Zero-Unit. See [Zero-Unit](zero-unit.md).

## Composite and Multidimensional Units

A Composite Unit is a Unit whose structure is defined using other Units.

A Multidimensional Unit is a Unit whose meaning includes multiple independent dimensions. It may be represented using component Units, but multidimensionality and composition are not necessarily identical concepts.

An Assembly Unit is a Unit formed by assembling other Units according to explicit composition rules. The exact distinction between Composite, Multidimensional, and Assembly Units remains to be specified.

## Relationships Between Units

Relationships between Units must be distinguished by their meaning. In particular, inheritance, containment, and classification are not interchangeable.

### Inheritance

Inheritance defines a derivation relationship between Unit definitions. A derived Unit may extend or specialize the rules and constraints of its base Unit, subject to compatibility rules.

The following conceptual diagram shows direction only; it is not Athqiw source syntax:

```text
Base Unit
   ^
   |
Derived Unit
```

Inheritance does not automatically mean that one Unit physically or structurally contains another Unit. The precise compatibility and substitution rules remain to be specified.

### Containment

Containment describes a structural relationship: a Unit is a component of another Unit's definition.

The following conceptual diagram is not Athqiw source syntax:

```text
Composite Unit
  +-- Component Unit A
  +-- Component Unit B
```

Containment is relevant to composite or assembly structures. It does not, by itself, imply inheritance or classification.

### Membership and Classification

Membership assigns a Unit to a category. Classification describes category relationships and does not imply that the category's Unit Rules are inherited by every member.

The following conceptual hierarchy is an example of classification, not Athqiw source syntax:

```text
Physical Quantity
  |
  +-- Length
        |
        +-- Meter
        +-- Kilometer
```

In this example, Meter and Kilometer are classified under Length, and Length is classified under Physical Quantity. This diagram represents classification, not necessarily inheritance or containment.

## Relationship Independence

A pair of Units may have more than one relationship, but each relationship must be established independently.

For example, a Unit may be classified as a Length and may also be derived from another Unit definition. Neither fact implies that it contains the category Unit or that classification grants inherited capabilities.

## Open Questions

- Does "ownership" remain the preferred term for entity-to-Unit association, or should the concept be renamed to Unit Association?
- Can a Unit contain the same component Unit more than once, and does component order matter?
- Are composite structures trees, directed acyclic graphs, or can they be recursive?
- What compatibility rules govern Unit inheritance?
- Can classification categories themselves be Units, or will Athqiw introduce a separate category entity?

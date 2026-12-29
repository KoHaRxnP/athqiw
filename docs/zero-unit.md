# Zero-Unit

Zero-Unit is a proposed built-in Unit intended to preserve a defined semantic state when an entity's Unit information has been reduced to the lowest defined Unit Depth.

Zero-Unit is not the absence of a Unit and is not equivalent to an uninitialized or missing Unit. Under the current proposal, primitive entities are the only entities directly associated with Zero-Unit.

Zero-Unit is intended to retain information such as:

- Origin: the original Unit associated with the entity.
- Provenance: the operations and transformations through which the current state was derived.

Origin and provenance are distinct. Origin identifies the starting Unit; provenance records relevant derivation history.

The following is a conceptual representation of information associated with Zero-Unit. It is not Athqiw source syntax or a finalized compiler data structure:

```text
Zero-Unit
  - primitive value
  - origin information
  - provenance information
```

## Information States

The compiler is intended to distinguish the following information states:

| State | Meaning |
| :- | :- |
| Preserved | The relevant Unit meaning is preserved. |
| Derived | A new meaning has been derived through an operation or transformation. |
| Unknown | The relevant Unit meaning cannot be guaranteed from the information available. |

The exact data model, state transitions, integrity guarantees, and amount of provenance retained remain to be specified.

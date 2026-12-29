# Zero-Unit

To maximize the expressive power of the language and ensure its consistency, a special unit called the "Zero-Unit" has been introduced.
A Zero-Unit is a built-in unit that internally stores information such as its origin and source (the source refers to the operation from which the Zero-Unit was derived). Primitives are the only entities that directly hold Zero-Units.
Internally, the structure is conceptually as follows:
```
Zero {
    primitive: Primitive,
    origin: Origin,
    provenance: Provenance,
    ...
}
```

In addition, the compiler internally distinguishes between the following three states:
| Status | Mean |
| :- | :- |
| Preserved | The unit's meaning is preserved |
| Derived | A different meaning has been derived through an operation |
| Unknown | The unit's meaning cannot be guaranteed |

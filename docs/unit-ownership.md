# Unit Ownership

## Can a single entity have multiple units?
A single entity cannot have multiple Units in a "flat" structure. However, it can have multidimensional units or assembly units. In other words, this is a model in which, even if you own only one Unit, that Unit itself is composed of multiple Units.
```
Entity
  |
  +-- Unit: CompositeUnit
        |
        +-- Component Unit A
        +-- Component Unit B
        +-- Component Unit C
```

## Is exactly one Unit required?
Every entity must have exactly one Unit. Even primitives have a [Zero-Unit](zero-unit).

## Are there any inheritance, containment, or membership relationships for Units?
Inheritance, containment, and membership relationships exist for units. By inheriting a unit, you can create a new unit with additional functionality. Furthermore, an inherited unit is contained within the unit from which it was inherited. It is helpful to think of a unit’s membership as a way to classify units. For example, `Meter` and `KiloMeter` can belong to `Length`. Furthermore, a unit can belong to an even larger “parent category.” For example, `Length` can belong to `PhysicalQuantity`.

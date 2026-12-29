# Unit Revocation

Unit Revocation reduces the Unit information associated with an entity. The current design uses the proposed Unit Depth model to describe the amount of Unit information retained.

Unit Depth is independent of Unit Universe levels. Revocation changes the Unit information depth; it must not be described as moving the entity to a lower Universe level.

The notations in this document are proposed syntax from the current design. They are not yet a finalized grammar.

## One-Level Revocation

The proposed notation for reducing Unit Depth by one level is:

```athqiw
:a
```

## Multiple-Level Revocation

The proposed notation for reducing Unit Depth by a specified number of levels is:

```athqiw
:(3)a
```

In this example, the intended reduction is three Unit Depth levels.

## Revocation to the Lowest Defined Depth

The proposed notation for reducing Unit information to the lowest defined depth is:

```athqiw
!:a
```

The lowest defined depth does not mean that the entity loses its Unit. Under the current proposal, the resulting primitive entity is associated with Zero-Unit, which preserves the distinction between a special Unit and the absence of a Unit.

The exact Unit Depth model, its lowest level, the interaction with primitive entities, and the information retained by each revocation form remain open design questions.

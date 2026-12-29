# Unit Reassignment

Unit Reassignment changes the Unit associated with an entity. One use case is restoring or assigning a Unit after Unit information has been reduced through Unit Revocation.

The following is the proposed notation in the current design. It is not yet a finalized grammar:

```athqiw
#<Unit>(a)
```

Reassigning a Unit requires one of the following:

1. A valid Unit conversion rule exists.
2. The entity can be verified to satisfy the target Unit's constraints.
3. The operation is explicitly marked and handled as unsafe.

The required conditions depend on the information state maintained by the compiler:

| State | Requirement |
| :- | :- |
| Preserved | Restoration to the original Unit may be permitted if the value and relevant provenance have not been invalidated. |
| Derived | Reassignment is permitted only when a corresponding Unit Rule justifies the transformation. |
| Unknown | Explicit verification is required; otherwise the operation must be treated as unsafe or rejected. |

The exact verification model, unsafe-operation mechanism, and conditions for restoring an original Unit remain open design questions.

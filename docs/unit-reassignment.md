# Unit Reassignment
There are many instances where, after removing a unit using `:` or `!:`, you need to restore the original unit. In such cases, use this unit re-assignment/restoration operator:
```athqiw
#<Unit>(a)
```

Reassigning units requires one of the following:
1. A valid unit conversion rule exists.
2. The universal conditions for the unit are verifiable.
3. It is treated as an explicit hazardous operation.

Additionally, when reassigning units, the required level varies depending on the state maintained internally by the compiler:
| State | Require |
| :- | :- |
| Preserved | Restoration to the original unit is permitted, provided the value has not been modified. |
| Derived | Permitted if a corresponding unit rule exists. |
| Unknown | Requires explicit verification or is treated as a hazardous operation. |

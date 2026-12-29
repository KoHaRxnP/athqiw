# Unit Revocation
Since unit has a recursive Unit Universe, operators are provided to reduce the unit by one level, multiple levels, or even down to the lowest level.

## One Level Revocation
To move it down one level, write it as follows:
```athqiw
:a
```
By writing `:` as a prefix for the definition, It's able to move down one level in the Unit Universe hierarchy.

## Multiple Levels Revocation
As an example, let's look at a case where we lower it by three levels:
```athqiw
:(3)a
```

## Down to the lowest level
Units can be reduced all the way down to the lowest level. It’s important to note that even when reduced to the lowest level, units do not disappear. The value at the lowest level is always a primitive, meaning it has a [Zero-Unit](zero-unit).
To strip units down to the lowest level, write the code as follows:
```athqiw
!:a
```

# Unit Identity

## Conditions Under Which Two Units Are Identical
First, if the units themselves are the same, the two units are deemed `Identical`. If you compare `Meter` and `Meter`, they are obviously the same unit. However, there are cases where units are deemed “Similar” even if their names differ. This occurs when their structures are identical. For example, if there are units `A` and `B` that implement only the `add` and `subtract` operations, respectively, `A` and `B` are deemed `Similar`. There is another pattern. For example, if there are units `C` and `D`—where `C` implements only the four operations `add`, `subtract`, `multiply`, and `divide`, and `D` implements only `add` and `subtract`—then `C` and `D` are judged to be `Inclusion<C, D>`.

## Static Judgment
Since the compiler understands unit information and verifies relationships at compile time, unit identity can be determined statically. This allows the concept of units to be handled independently of runtime.

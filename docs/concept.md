# Concept

In Athqiw, all elements that make up a language—such as values, functions, expressions, statements, rules, and definitions—are represented with the Unit as the central element.

## Unit
A Unit is a fundamental building block of a language.
Generally, in programming languages, values, types, functions, and statements exist as distinct concepts.
However, in this language, they are all treated within a common framework called a Unit.
The phrase "has a unit" as used here does not mean that everything has the same unit. Each is defined and classified by a different unit.

## Unit Universe
Just like the “Universe Hierarchy” in Lean 4, there are hierarchical universes.
In other words, the structure is as follows:
$$
\mathcal U_0 : \mathcal U_1 \\
\mathcal U_1 : \mathcal U_2 \\
\mathcal U_2 : \mathcal U_3 \\
$$

A distinction is made between individual Units and the Universe that contains them.

## Unit Definition
Users can define units.
Here, the definition of a unit itself has a unit.

## Unit Rule
A Unit Rule is a rule that defines the capabilities and constraints of a Unit.
It plays a role similar to that of an interface in OOP.
```athqiw
rule Add<R> {
    operation add(other: R) -> R
}
```

A Unit itself does not have implicit computational capabilities.
It acquires computational capabilities only when a Unit Rule is implemented.
```athqiw
unit Integer {
    apply Add<Integer> {
        operation add(other: Integer) -> Integer {
            # ...
        }
    }
}
```

# Unit Rule

## Rule Implementation
A Unit can implement multiple Unit Rules:
```athqiw
rule Add<R> {
    operation add(other: R) -> R
}

rule Subtract<R> {
    operation subtract(other: R) -> R
}

unit Integer {
    apply Add<Integer> {
        operation add(other: Integer) -> Integer {
            #- ...
        }
    }

    apply Subtract<Integer> {
        operation subtract(other: Integer) -> Integer {
            #- ...
        }
    }
}
```

## Rule Composition
Since a Unit Rule is itself a Unit, you can use and combine it with other Unit Rules.
```athqiw
rule Arithmetic<R> {
    require Add<R>
    require Subtract<R>
}
```
This allows you to reuse the rules that make up the capability framework.

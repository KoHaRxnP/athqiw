# Overview

Athqiw is a Unit-Centric Programming Language. Every language entity has a Unit, and Units form the central semantic framework of the language.

## Basic Principles

- A Unit is a first-class semantic entity.
- Every entity has exactly one directly associated Unit.
- A Unit is itself an entity and therefore also has a Unit.
- A Unit describes identity, interpretation, constraints, capabilities, and permitted transformations.
- Computational capabilities are acquired through Unit Rule implementations.
- Units can be defined, composed, and constructed recursively.
- Unit Universe provides the hierarchy for Units and their meta-level associations.
- Unit Universe and Unit Depth are separate design dimensions.
- Zero-Unit is a special Unit, not the absence of a Unit; under the current proposal, primitive entities directly use it.

These principles describe the current proposed model. Details marked as open in the individual documents are not finalized language specifications.

## Core Documentation

- [Concept](concept.md)
- [Unit Semantics](unit-semantics.md)
- [Unit Ontology](unit-ontology.md)
- [Unit Identity](unit-identity.md)
- [Unit Ownership](unit-ownership.md)
- [Unit Rule](unit-rule.md)
- [Unit Composition](unit-composition.md)
- [Unit Transformation](unit-transformation.md)
- [Unit Reassignment](unit-reassignment.md)
- [Unit Revocation](unit-revocation.md)
- [Zero-Unit](zero-unit.md)
- [Primitive](primitive.md)
- [Recursive Unit Definition](recursive-unit-definition.md)

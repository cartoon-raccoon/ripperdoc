# The Entity Model

Entities are the core abstraction that `ripperdoc` is built around. They are the fundamental objects that this tool manipulates. Every operation made available by `ripperdoc`, can be defined in terms of operations on an entity, and the primary addressable object (as the target of those operations) is ultimately an entity.

## Design Decisions

While the entity model is quite abstract, it is ultimately still a reflection of concrete implementation choices and conventions established by the Cyberpunk modding ecosystem. Therefore, some decisions are made that might seem arbitrary in an abstract context, but were ultimately made because they best reflect the ecosystem that the entity model attempts to reflect.

## Notation

This document will use a special notation system for expressing logical predicates and inter-entity relations. It borrows from both C-style syntax and mathematical notation.

### Designators

Entities are referenced in expressions and notation using designators, which are single-lowercase-letter expressions, e.g. `a` or `b`. They must always be lowercase, as uppercase letters (e.g. `E`) refer to sets of entities.

### Operators

- `&&` and `||` are the logical AND and OR operators respectively. They can be combined with entity designators to create logical expressions that indicate a predicate about the state of those entities. For example, `A && B` means expressions `A` and `B` are both true, while `A || B` means either one is true, possibly both.
- `^` is the XOR (exclusive OR) operator. It means either operand must be true, not neither, and not both. For example, `A ^ B` means either `A` or `B` is true, but not both at the same time, and also not neither.
- `=>` denotes a logical implication, i.e. if-then. For example, `A => B` means if `A` is true, then `B` is also true. By extension, a logical equivalency, i.e. if and only if, shortened to iff, is denoted `A <=> B`, and is equivalent to `(A => B) && (B => A)`. Note that unlike mathematical notation, it cannot be inverted to `<=`, as that is the non-strict subset operator, defined below.
- `~` generally denotes the truth value inverse. When prepended to a logical expression, it denotes the inverse of that expression. For example, `~(A && B)` is equivalent to `~A || ~B`, as per De Morgan's laws.
- `<` and `<=` are the subset operators. `<` indicates a strict subset, while `<=` indicates a non-strict subset. `{}` indicates the empty set.
- `&` and `|` are the intersect and union operators respectively. They operate on sets. Take care not to confuse them with the logical AND and OR operators.
- `=` and `!=` are the equal and not equal operators respectively, in their standard meanings.

Specific relational notation is introduced in that relation's section.

### Sets

We also introduce one main set that applies everywhere in this document: the set of all entities `E`. Certain relations will introduce additional sets (e.g. `S` or `C`, explained below).

### Predicate Functions

TODO: `En(e)`, `Dis(e)`, `Part(e)`, `Supp(e)`, `Dep(e)` etc.

By convention, all predicate functions return `true` or `false`. If a function expression stands on its own, it is read to have returned `true`, e.g. (`Dep(e)` on its own means `e` is dependable). To make it false, it is prepended with `~`.

## Relations

Entities can define relations to other entities. These relations are what define the structure of the entity model, and define the validity of operations executed by `ripperdoc`.

### Ownership

An entity can own other entities. This allows multiple entities to be grouped into a single logical unit, and then be acted upon as that unit. Entities that own other entities are called composite entities, while entities that do not are called simple entities. Entities owned by a composite entity are referred to as its *constituents*. Formally, if an entity `b` is owned by an entity `a`, we write it as `a << b`, read as "`a` *owns* `b`". We also define the set `C <= E` as the set of composite entities, and `S <= E` as the set of simple entities. Note that `C` and `S` are disjoint; that is, `C & S = {}`. Constituents of composite entities do not count as members of `C`; ownership is orthoganal to this.

Ownership is limited to a single level, that is, composite entities cannot own other composite entities, only simple entities. This restriction is an arbitrary one, but is imposed for the sake of simplicity (see Design Decisions above).

#### Primary and Auxiliary Constituents

A composite entity can contain two different types of constituents: these are the primary and auxiliary constituents.

Primary constituents decide *dependability*. Dependability is more formally defined below, but informally, a composite entity is dependable when its enabled primaries form a non-empty, maximally-compatible set. Formally, if an entity `b` is a primary constituent of a composite entity `a`, we write it as `a <<= b`. We define the set `Pri(e)`, where `e` is a composite entity, as the set of primary constituents of `e`.

Auxiliary constituents, on the other hand, never affect dependability. They add something else on top of the primary constituents. Formally, if an entity `b` is an auxiliary constituent of a composite entity `a`, we write it as `a <<@ b`. We define the set `Aux(e)` as the set of auxiliary constituents of the composite entity `e`.

Important to note is that primary or auxiliary ownership implies general ownership. That is, `(a <<= b) => (a << b)`, and `(a <<@ b) => (a << b)`.

#### Single Primary Entities

A composite entity `e` is said to be "single-primary" when only one of its primary constituents can be enabled at any given time. Formally, this is defined as mutual incompatibility among all the elements of `Pri(e)`:

```text
for all a, b, a != b in Pri(e), a >< b
```

Where the operator `><` describes an incompatibility relationship, defined below.

#### Freestanding Auxiliaries

TODO

### Dependency

Sometimes, a mod requires the functionality of another mod in order to work correctly. This is called a dependency. Entities can declare a dependency relation on another entity, where the first entity (referred to as the *dependent*) is said to depend on (or to require) the second (the *dependency*). Formally if an entity B is a dependency of entity A, we write it as `a -> b`, and indicates the following logical predicate:

```text
En(a) => Dep(b)
```

That is, if `a` is enabled, then `b` must be dependable. The exact semantics of "enabled" and "dependable" are defined in the "State" section further down.

Note that the exact meaning of "must" is operation specific. In the context of an `enable` operation, it means `b` must be *made* dependable, if it isn't already. In the case of a consistency check, it means `b` must *already* be dependable, otherwise we have an unsatisfiable condition, and the consistency check fails.

For a dependent to be validly enabled, all of its dependencies must be able to be validly enabled. The set of dependency relations is called a dependency graph, and is used by `ripperdoc` to ensure that the install state is consistent and correct, by also enabling dependencies of the target of an enable operation, or refusing to disable a dependency of another enabled entity, among other things. (Enabling an entity is one of the *operations* that can act on entities, which are defined below.)

Dependencies can also be *optional*. Optional dependencies do not need to be enabled in order for their dependent to be validly enabled. Formally, we write it as `a ->> b`, and define it as:

```text
En(a) => (Dep(b) || ~Dep(b))
```

Since this is essentially a tautology (i.e. always true), this means an optional dependency adds no constraints to the dependency resolver, which is what we want.

There can also be alternate dependencies, although this is rare. This is where instead of declaring a dependency on a single entity, an dependent declares a dependency on a set of entities, where each element in that dependency set can equivalently fulfill that dependency. Formally, given an alternate dependency set `D` of entity `a`, it is written `a -> D` and defined as:

```text
for all b, c in D, a -> b ^ a -> c
```

Since dependencies are mutually exclusive, it follows that the set `D` must be mutually incompatible:

```text
for all e, f in D, e >< f
```

Dependency relations can also be defined between the constituents of a composite entity, which affects how the enable operation acts on the composite entity as a whole. In a similar (but not quite identical) vein, dependency relations bypass ownership relations, that is, they are not restricted by ownership relations, or have to "pass through" them. Entities can declare dependencies on individual constituents of a composite entity, without also establishing a dependency on the composite entity itself, known as a *penetrating* dependency. Additionally, individual constituents can declare dependencies on other entities, without having their owning entity declare that dependency too.

### Incompatibility

Sometimes, two mods cannot be active at the same time, since they might modify or replace resources used by the other, resulting in incorrect game behaviour, or outright crashes. This relationship between two mods is known as an incommpatibility, and these two mods are said to be incompatible. An entity can declare an incompatibility relationship with another entity, which means these two entities cannot be enabled at the same time. Unlike dependency, compatibility is a symmetric relationship: if entity A is incompatible with entity B, then entity B is also incompatible with entity A. Formally, we write this relationship as `a >< b`, read as "`a` is incompatible with `b`", or "`a` conflicts with `b`", and is defined as:

```text
~(Dep(a) && Dep(b))
```

Similar to dependency relations, incompatibility relations can also be defined between the constituents of a composite entity, which in turn affects how the enable operation acts on the composite entity as a whole. Entities can also declare incompatibilities with individual constituents of a composite entity, without also establishing an incompatibility with the composite entity itself, although there will be some caveats to this (see below). This is known as an *external* incompatibility.

### Relation Interactions

Relations between entities constrain the set of valid configurations, and define the structure of any given installation. They also determine whether a given operation is valid (further information below). For example, attempting to enable entity A while an incompatible entity B is currently enabled is invalid, and this is also affected by dependency relations entity A has with other entities, because enabling A is also invalid if any of its dependencies (and recursively, their dependencies, known as transitive dependencies) are incompatible with entity B, even if entity A is not directly incompatible with B. Incompatibility with an entity through dependencies is called *transitive* incompatibility.

## State

Entities in general have two core states: active state and dependability. While they are related, they are not the same thing.

### Active State

This is whether the entity is enabled or disabled (or even something else). The exact set of possible active states is specific to the type of entity (composite or simple).

#### Simple Entities

Simple entities live up to their name here by being quite simple. They have two possible active states: enabled or disabled. At any given time, they are in either of these two states.

#### Composite Entities

Composite entities are more complex. Since they own simple entities, their active state is a function of the active state of their constituent entities. Composite entities have three possible active states: the standard enabled and disabled, as described above, but also a third *partial* state, which indicates that some components might be disabled while the others are enabled.

A composite entity is defined as *partial*, when at least one of its constituents is enabled.

One of the implications of this definition of active state is that if the eligible set only contains one entity, partiality is an impossible state for the composite entity (with respect to that particular starting constituent, of course).

### Dependability

During dependency resolution, the active state of an entity is not a sufficient signal to determine whether or not it can be counted as "enabled" for this purpose. If it is fully enabled or disabled, sure, but what about partial state? Consider the following two cases involving a composite entity A, which is a dependency for another entity B. For simplicity, fix a starting constituent A1 for A. All states are with respect to this starting constituent.

1. A is partial. The eligible set contains a constituent C that provides the functionality required by B. B is enabled. Therefore, the dependency relation between B and A is fulfilled, and partial is a valid state given the dependency.
2. Now consider the same conditions: A is partial, C provides the functionality required by B. The difference now is that C is *disabled*. Suddenly, the dependency relation between B and A is no longer fulfilled, and partial is no longer a valid state.

This shows that active state alone is not a sufficient indicator of whether it is valid as an "enabled" dependency. Therefore, entities have a second state, called *dependability*. Broadly, an entity is dependable if it is able in its current state to serve as a valid dependency. Additionally, dependency resolution algorithms generally cannot handle non-binary states. To a dependency resolver, being installed/enabled is a pure binary state; it either is or isn't, and cannot accommodate in-between states like "partial".

Important to note is that dependability is intrinsic to the entity being checked; it does not depend on which entity declares the dependency. Dependencies target entities directly, rather than abstract capabilities or functionality provided by those entities. If a mod requires an entire mod, its dependency targets the composite entity. If it only requires a particular component, its dependency targets that component. The functionality or resources provided by an entity may explain why another entity depends on it, but do not themselves constitute the dependency target.

For simple entities, the definition is simple: A simple entity is dependable if and only if it is enabled. In other words, dependability and active state are equivalent.

For composite entities, however, as the current model stands, there is no way to reliably determine dependability, because there is no way to differentiate between its constituents. In the current model, there is no way to say "enabling this constituent makes the entity dependable, while enabling this doesn't". In order to make that determination, something else has to supply that definition. This is where the extensibility of the entity model comes in.

The dependability calculation expects a predicate function to be supplied by an extension to the model. This extension would likely also extend the state and properties of entities, and introduce a hierarchy of entity types, that would allow it to make that differentiation. This predicate takes the composite entity to be evaluated, and indicates whether it is dependable or not.

### Suppression

TODO

### Aggregate State

The aggregate state, as the name suggests, is the combined state of all entities. The main property of the aggregate state is *consistency*, which is defined as whether the individual states of all entities are correct with respect to the dependency and compatibility relations defined among them. If any set of entity states violates any defined relation, the aggregate state is considered *inconsistent*. Otherwise, the aggregate state is *consistent*.

For example, consider a set of entities A, B, and C. A and B are simple entities, while C is a composite entity. A and B are incompatible, while A depends on C.

Say A and B are both enabled. the aggregate state of this set is *inconsistent*, because A and B are incompatible. Next, say A is enabled, while B is disabled and C is partial, but not dependable. This is also an inconsistent aggregate state, since A depends on C. Finally, say A is enabled, B is disabled, and C is fully enabled (which implies it is dependable). This is a consistent aggregate state, since none of the established relations between these entities is violated.

## Operations

Operations are actions that change the state of an entity. There are two operations defined on entities: `enable` and `disable`. These operations modify the active state of the entity.

### Validity

An key property of an operation is its validity. An operation can either be valid or invalid. This is determined by the relations defined by the target of the operation. Formally speaking, an operation is invalid if and only if it *would cause* the aggregate state to become inconsistent. For example, as discussed above, enabling an entity A that is incompatible with an entity B is an invalid operation, because it makes the aggregate state inconsistent. An invalid operation will have no effect on its target, and consequently no effect on the aggregate state.

### Enable

TODO

### Disable

TODO

## Mods and Components

The Mod and Component model is an extension of the entity model to provide additional states and relations, and to act as the bridge between the abstract entity model and concrete implementation. This model defines the effects of an entity's active state in terms of filesystem operations, as well as addressability (how a particular entity is addressed and referred to). This model also extends the kinds of state an entity might have, and adds other operations that can target entities. This model also fixes the starting constituent of a given composite entity, so its active state is always deterministic.

## Implementation Notes

While formally, the entity model and the mod-component model are integrated but ultimately separate, the implementation merges these two models into one unified model, because it's easier and more performant. These two models are split in theory, to make it easier for a human developer to reason about the expected behaviour of various operations.

# Glossary

The source of truth for what each word in this tool means. Strings, tests, the plan and the README use a term in the sense given here.

Write each entry as a `### Term` heading, then one or two plain sentences, then an optional `Not:` line listing words that must not be used for it. A number a rule decides is a `{placeholder}` the core fills, so the glossary cannot disagree with the rules. Keep entries in alphabetical order. `crates/core/tests/copy.rs` checks the format, the placeholders and the `Not:` words; `TONE.md` governs the prose.

<!--
An example entry. It sits inside this comment, so it does not count.

### Spout

Where slush comes out. Each line has up to {line.spouts} spouts.

Not: tap, dispenser, nozzle
-->

### Algebra

Rewriting math without changing its value.

### Base

The thing that is raised to a power, such as the x in x^{two}.

### Cancel

To remove two things that undo each other, such as x and −x in a sum.

### Chain rule

The rule for one function inside another: take the outside’s derivative, then multiply by the inside’s derivative.

### Constant

A number that does not change when x changes, such as {five}.

### Constant multiple rule

The rule for a constant times a function: the constant stays, and the function is replaced by its derivative.

### Constant rule

The rule for a constant on its own: its derivative is {zero}.

### Cos

A function that repeats, like sin. It starts at its highest point when x is {zero}.

### Curve

The line a function makes when each x is matched with the function’s value there.

### Derivative

A new function that gives the slope of the original function at each x where that slope exists.

### e

A fixed number close to {e}. The function e^x is its own derivative.

### Exponent

The small raised number that says which power is used, such as the {two} in x^{two}.

### Factor

One of the things multiplied together in a product.

### Function

A rule that takes a number x and gives back one number.

### Inside and outside

In sin(x^{two}), x^{two} is the inside and sin is the outside.

### Known derivative

A derivative that was worked out once and is used as it is, such as cos(x) for sin(x).

### Like terms

Parts of a sum that differ by their number alone, such as {two}x and {five}x.

### ln

The function that undoes e^x. ln(x) is the power of e that gives x.

### Measured slope

The slope between two points on the curve that are very close together.

### Power

A number or function multiplied by itself, such as x^{two}, which is x times x.

### Power rule

The rule for x to a constant exponent: the exponent comes down to the front, and the new exponent is {one} less.

### Prime mark

The mark ′ after a function. It means the derivative of that function.

### Product

Things multiplied together.

### Product rule

The rule for two factors: the first’s derivative times the second, plus the first times the second’s derivative.

### Quotient

One thing divided by another.

### Quotient rule

The rule for one function over another: the top’s derivative times the bottom, minus the top times the bottom’s derivative, all over the bottom squared.

### Simplify

To rewrite something in a shorter form without changing its value.

### Sin

A function that goes up and down between −{one} and {one}, and repeats.

### Slope

How steep a line is: how much it goes up or down for each {one} it moves right.

Not: steepness rate, gradient

### Square root

The number that gives the original when it is multiplied by itself. sqrt(x) means the square root of x.

### Sum

Things added together.

### Sum rule

The rule for parts joined by + or −: find the derivative of each part, and keep the signs.

### Tan

The function sin(x) divided by cos(x).

### Tangent line

The straight line that touches a curve at a point and has the same slope as the curve there.

# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/crypto-bigint-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: the proofs say nothing about time or memory use, and a program can end
because it has no stack or heap left. **Timing is not proved.** The
operations that the README names are written so that branches and addresses don't depend on values, in the source;
whether the compiled program keeps to it is neither proved nor measured, and the `_vartime` functions, `bits`, the
shifts and reading bytes do depend on values. A report that the compiled code of one of the named operations takes a
time that depends on a value is welcome.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).

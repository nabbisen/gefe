# Carried code

`gefe-math` carries two functions as code. gefe promises the same result on every platform, and the math functions of a platform do not keep that promise ([ADR-0009](../../docs/src/adr/0009-numerics.md)). A dependency at run time is not taken for them ([ADR-0018](../../docs/src/adr/0018-dependencies-and-features.md)). This file is the record that [ADR-0030](../../docs/src/adr/0030-supply-chain.md) asks for: for each carried file its origin, the version, the license and the date.

## The files

| File | Origin | Version | License | Taken on |
|---|---|---|---|---|
| `src/sqrt.rs` | The `libm` crate, file `src/math/generic/sqrt.rs`. That file names its own origin: `musl`, `src/math/sqrt.c` | 0.2.16 | MIT | 2026-12-15 |
| `src/ln.rs` | The `libm` crate, file `src/math/log.rs`. That file names its own origin: FreeBSD, `lib/msun/src/e_log.c`, by Sun Microsystems | 0.2.16 | MIT, as the `libm` crate states it for all of its files. The file also carries a notice of Sun Microsystems, which permits use, copying, modification and distribution "provided that this notice is preserved". It is preserved | 2026-12-15 |

The `libm` crate is published on crates.io. Its sources are in the repository `https://github.com/rust-lang/compiler-builtins`.

Each carried file keeps the notices that it came with, at its top. Everything else in this crate is gefe's own, under the Apache License, Version 2.0: the check of the floating-point environment, and all tests. The license expression of the crate is therefore `Apache-2.0 AND MIT`.

## How the code is held to its origin

The tests of this crate compare each function with the `libm` crate, at exactly the version of the table: on a table of special values and on generated arguments, bit for bit. Where the origin returns a NaN, the function has to return a NaN; which NaN is not compared ([ADR-0040](../../docs/src/adr/0040-nan-results.md)). The manifest pins that version, and takes the crate without the feature that would let it use a routine of the processor: the comparison is with the origin's code, not with the machine.

One test does not use the origin. It proves, with whole numbers, that the square root of a generated number is the nearest `f64`. A defect that the carried code shared with its origin would pass every comparison with it.

## What was changed

The code computes what its origin computes. It was changed where gefe's rules ask for it: one type, no `unsafe` code, no code that is chosen by platform, and no conversion that can lose a value.

**`src/sqrt.rs`**

- The origin is written for every float type. The file is written out for `f64`: what the origin reads from its traits of float types stands here as constants.
- The origin has two ways of handling the exponent, one for types of 32 bits or fewer. Only the way that `f64` takes is here. The rounds at a quarter of the width, which the origin has for `f128`, are left out: `f64` has none.
- The origin's traits of integers are replaced by one private trait, `Width`, for the two widths that the iterations run at.
- The origin returns a status beside the result, and takes a rounding mode that it does not use. Neither is here.
- The origin first asks whether the processor has a routine. That is left out: it is the reason for carrying the code.
- Hints to the compiler about rare paths, and an attribute of a tool that proves the absence of panics, are left out.
- The table of first estimates, `RSQRT_TAB`, is unchanged.

**`src/ln.rs`**

- The function is named `ln`. The origin names it `log`.
- Each constant is written by its hexadecimal value. The origin gives both forms, and names the hexadecimal one as the intended one. The decimal form stands beside it as a comment.
- For a number below zero the origin computes `(x - x) / 0.0`, to raise a flag of the processor on the way to a NaN. The file returns `f64::NAN`: Rust has no access to that flag, and gefe's lints refuse a difference of equal operands. The result is a NaN either way.
- Conversions between number types are written with `from` and `cast_signed` in the place of `as`.
- An attribute of a tool that proves the absence of panics is left out.

The tests of the origin are not carried. The tests of this crate are gefe's own.

## Changing carried code

A change to a carried file that changes a result is a change of results, and is announced as one ([ADR-0030](../../docs/src/adr/0030-supply-chain.md)). Taking a newer version of the origin is such a change when its results differ: the version in the table above, the version in the manifest and the date change together, and the tests decide whether a result moved.

## The license of the carried code

The `libm` crate is under the MIT license. Its file `LICENSE.txt` says, at version 0.2.16:

```text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

and, after the text of the Apache License, which its contributors also grant:

```text
This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------

Copyright notices are retained in src/* files where relevant.
```

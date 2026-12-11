# Math

## Synopsis

```rust
use una::math::{clamp, map, map_clamped};

let duty = map(sensor, 0, 1_023, 0, 100);
let safe = clamp(duty, 0, 100);
let limited = map_clamped(sensor, 0, 1_023, 0, 100);
```

## Description

`math` contains integer helpers that replace the small routines every firmware
project rewrites. Everything works on `i32` with 64-bit intermediates where a
product could overflow. No floating point is used, so the module adds no `libm`
or soft-float support.

The module is enabled by the optional `math` feature and is also available on
the host for tests.

## Functions

| Function                                               | Description                                      |
| ------------------------------------------------------ | ------------------------------------------------ |
| `clamp(value, min, max) -> i32`                        | Bounds a value; reversed bounds are swapped.     |
| `map(value, in_min, in_max, out_min, out_max) -> i32`  | Linear map; extrapolates outside the input.      |
| `map_clamped(value, in_min, in_max, out_min, out_max)` | Linear map clamped to the output range.          |
| `lerp(start, end, numerator, denominator) -> i32`      | Integer interpolation; zero denominator is safe. |
| `abs(value) -> i32`                                    | Absolute value, saturating at `i32::MAX`.        |
| `sign(value) -> i32`                                   | Returns `-1`, `0`, or `1`.                       |
| `deadband(value, band) -> i32`                         | Removes a small band around zero.                |
| `wrap(value, modulus) -> i32`                          | Wraps into `0..modulus`, including negatives.    |

## Notes

- `map` divides by `in_max - in_min`; a degenerate input range returns
  `out_min` instead of trapping.
- Results that overflow `i32` saturate instead of wrapping.
- `clamp`, `abs`, `sign`, and `deadband` are `const fn`. `map`, `lerp`, and
  `wrap` use the compact runtime division helper.

## See also

- [Filters](filters.md)
- [Units](units.md)

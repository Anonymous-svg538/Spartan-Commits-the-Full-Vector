# Toy-field expected values do not port to the real field

Type: pitfall. Hit while moving `mle` from a `u64` toy modulus to `field::F`.

## Symptom

`eq_known_values` failed immediately after the switch:

```
left : [24, ell-28, ell-30, 35]
right: [24, 981, 979, 35]
```

The test vector had been computed over F_1009 earlier, where `-28` prints as `1009 - 28 = 981`
and `-30` as `979`.

## Cause

The entries are field elements, not digits. Over ell the same elements are `24, -28, -30, 35`:
the negatives stay negative because ell is ~2^252. A test vector recorded in a small field
is only valid in that field.

## Conclusion and guard

- Assert the algebraic value (`-F::from_u64(28)`), not the decimal rendering of a different
  field.
- The test additionally pins the products (`24*35` and `28*30`), so a sign or ordering slip
  fails even if the individual entries were adjusted by hand to make the test pass.
- General rule for this project: any expected value that came from a `p = 1009` or `p = 101`
  experiment (the early Python scripts) must be re-expressed symbolically or recomputed in
  ell before it goes into a Rust test.

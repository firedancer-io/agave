# agave-conformance

Conformance harnesses for Agave, and the Agave target for
[solfuzz](https://github.com/firedancer-io/solfuzz).

The shared object `libagave_conformance.so` exports every conformance
harness (`sol_compat_*`), from this crate and from `svm-conformance`,
plus the feature lists that solfuzz reads with
`sol_compat_get_features_v1`.

## Build

```sh
# Debug target
make conformance

# Release target
make conformance_release

# Fuzzing target (for Honggfuzz, with instrumentation)
make shared_obj_hfuzz
```

`make shared_obj_hfuzz` writes
`target/hfuzz/x86_64-unknown-linux-gnu/release-with-debug/libagave_conformance.so`.

## Feature lists

The lists live in `src/features.rs`. `HARDCODED_FEATURES` are always
on. `SUPPORTED_FEATURES` are the ones the fuzzer may turn on or off:
every feature in `agave_feature_set::FEATURE_NAMES` that is not
hardcoded. A new feature gate is supported automatically; add it to
`HARDCODED_FEATURES` to pin it on instead.

## Test vectors

```sh
# Pinned release of firedancer-io/test-vectors
../ci/download-test-vectors.sh
make test_vectors

# A local test-vectors checkout
make test_vectors FIXTURES=/path/to/test-vectors
```

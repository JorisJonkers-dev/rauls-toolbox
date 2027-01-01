# Fuzzing nvdata-nif

The directory is its own Cargo workspace, so `libfuzzer-sys` stays out of the shipped crates. Pull requests type-check the targets (`cargo xtask fuzz check`) and replay the seeds (`cargo xtask fuzz replay`). Locally, with a nightly toolchain:

```sh
cargo +nightly fuzz run --fuzz-dir crates/nvdata-nif/fuzz model -- -max_total_time=60 -rss_limit_mb=2048
```

| Target | Calls | Beyond "does not panic" |
| --- | --- | --- |
| `model` | `Model::read`, on a sound file with the words that the input names changed, or on the input as it is | A model that reads is within the limits, every triangle has its vertices, every number is finite, and its parts come back the same from a file of their own |
| `figure` | `Figure::read` and `Skin::influences`, in the same two ways | Every number of a node, a bone, a vertex or a corner is one that is there, and the figure comes back the same from a file of its own |
| `motion` | `Motion::read` and `Track::at`, in the same two ways | Every value is finite at every time and the same when it is asked for again, and the animations come back the same from a file of their own |
| `solid` | `SolidModel::read`, in the same two ways | Every number is finite, no size is below 0, every corner is one that is there, and the shapes come back from a file of their own, but for the last digits of a length |
| `joints` | `JointedBones::read`, in the same two ways | Every number is finite, every joint names two bodies that are there, its directions have the length 1 and are square to each other, its angles are in order, and the bodies come back from a file of their own |
| `shapes` | `Shapes::read`, `Mover::at` and `Mover::weights`, in the same two ways | Every number of a shape at a time is one and finite, and the shapes come back the same from a file of their own, but no shape of more than 65,535 corners is written and read again |
| `particles` | `Particles::read`, in the same two ways, on the made-up model of `nvdata_testkit::particle` in a new and in an older file | Every number of an object or a modifier is one that is there, every number is finite, and the particles come back the same from a file of their own |

The container itself and the reader of LOD blocks have their targets in `fuzz/lodwright`.

`seeds/` is made by the test `the_committed_fuzz_seeds_are_the_generated_ones` of `nvdata-nif`. `UPDATE_GOLDEN=1` writes the files anew.

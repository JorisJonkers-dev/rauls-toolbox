# nvplay-testkit

Builders for tests of the `nvplay` family and of everything that uses it.

| Item | Builds |
| --- | --- |
| `PlanBuilder` | A sealed `LaunchPlan` with made-up paths |
| `RecordBuilder` | An `OwnershipRecord` |
| `InstallTree` | A synthetic install on disk: a root folder with a `Data` folder and the files a test names |

Every name and value is made up. Nothing here is copied from the game, and nothing a test writes is committed: tests write into a temporary folder.

This crate is never a normal dependency. List it under `[dev-dependencies]`.

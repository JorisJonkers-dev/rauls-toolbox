# nvsim-testkit

What the tests of the simulation crates share. Everything in it is made up.

Role: `testkit`. Only tests depend on it.

| Item | Is |
| --- | --- |
| `Plugins` | Generated plugins in a load order, with their record table: what a game starts from |
| `placed` | The record of a reference that a plugin puts at a place |
| `schema` | The layouts of the records of Fallout: New Vegas, from `nvdata-records` |

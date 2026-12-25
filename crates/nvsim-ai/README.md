# nvsim-ai

What people do by themselves: the ground they can walk on, the way over it, the task of the hour, and the walk to its
place.

The rules are pure functions over plain data and know no store.

| Part | What it is |
| --- | --- |
| `Mesh` | The ground of one record, checked |
| `Grounds` | Every mesh of a game, with the joints between them and the doors |
| `Search` | Finds the cheapest `Way` over them, some steps at a time |
| `choose` | Takes a `Task` from the list of a person, by its `Schedule` and its conditions |
| `Area` | The place of a task, and the one rule for who has arrived there |
| `Round` | The markers of a patrol, in their order |
| `numbers` | Every number that this engine chose |

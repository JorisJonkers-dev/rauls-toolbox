# Observation requests

One file per question put to the running game or to the player's data files. Copy
[`../_templates/observation.md`](../_templates/observation.md). The loop is in
[docs/research-method.md](../../docs/research-method.md#the-observation-loop).

A request holds the method and a few measured values. It never holds a capture, a frame, a
save, or any text from the game. The capture stays in the private store on the machine that
made it; the request names it by handle.

A refuted request stays here. Knowing what is not true is worth keeping.

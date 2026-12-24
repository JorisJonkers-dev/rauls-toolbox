# nvdiag-api

The jobs of diagnostics, for every program that offers them.

Role: `service`. A job takes a request, reports progress, listens to a cancel and gives an outcome that can be written as JSON. The caller gives the folder and the time.

| Job | Does |
| --- | --- |
| `logs` | Reads the run logs of a folder, keeps the records that match a query and a time, and shows the newest or counts them by key. Lines that are not records are reported. With `follow` it shows the last records and then each new one, as parts of the result, until it is cancelled |

`text` writes the outcome of `logs` for a terminal, with control characters written out.

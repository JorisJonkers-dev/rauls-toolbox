# raul-job

What a job is, for the single `raul` interface ([ADR 0056](../../docs/adr/0056-one-interface-raul.md)).

A job spec (name, command path, help, feature page, parameters made from the request's JSON Schema, tool set, faces), the `Job` trait and
its typed `Entry`, the registry (no duplicate name or path; a job that changes something has a plan or a reason for having none), the one parser from command-line words or JSON to a request, the exit codes
(0 to 5) and the printing of an outcome. No input or output: the command line, the tool server and the window runner do that.

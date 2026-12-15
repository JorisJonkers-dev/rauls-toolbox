# registry

Data that would otherwise be one long shared list, kept as one file per entry: `registry/<kind>/<area>/<id>.toml`. Scenarios and settings live here. Entries are discovered at build time. Nobody keeps a list of them by hand, so two changes rarely edit the same file.

# nvbase-discover

Build-script helpers that find entries as files, so that nobody keeps a list by hand.

| Function | Gives |
| --- | --- |
| `data_files(dir, extension, const_name)` | Code that embeds every data file of a folder as `(stem, text)` |
| `declared(dir)` | Code that declares every Rust file of a folder as a module |
| `modules(dir, function, target_type)` | The same, and code that calls one function of each |
| `joined_enum(dir, name, part)` | Code that joins the type `part` of every Rust file of a folder into one enum, with a `From` for each, the list of names, and a macro that hands a value to its part |

All sort by file name and return the paths to watch. `Generated::emit` writes the code to
`OUT_DIR` and prints the `cargo::rerun-if-changed` lines.

Use it from `build.rs` only, as a build dependency. The guide is
[docs/extension-points.md](../../docs/extension-points.md).

A file's stem is its id: lower case letters, digits and `_`. Any other name fails the build, and so does a word of
Rust, such as `move`, for a file that becomes a module. The error names the file.

## One enum from a folder

A crate that joins the commands and the events of all domains has one file per domain, which exports a type `Command`
and a type `Event` and has a function `register`. Its `build.rs` calls `modules` once, to declare the files, and
`joined_enum` once for each enum:

```rust
let domains = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/domains");
nvbase_discover::modules(&domains, "register", "crate::Parts")?.emit("domains.rs")?;
nvbase_discover::joined_enum(&domains, "Command", "Command")?.emit("command.rs")?;
nvbase_discover::joined_enum(&domains, "Event", "Event")?.emit("event.rs")
```

Include the three files in one module. The file `wide_world.rs` becomes the variant `Command::WideWorld`. What the code
looks like is in [tests/joined/golden/command.rs](tests/joined/golden/command.rs). When the files have nothing to
register, `declared` declares them, and `Generated::and` puts both pieces of code into one file.

The macro is called like the enum. It does one thing with every part, below the place where the code is included:

```rust
impl Command {
    pub fn apply(&self, world: &mut World) {
        command!(self, part => part.apply(world));
    }

    /// The command that the file with this name reads.
    pub fn read(name: &str, bytes: &[u8]) -> Option<Self> {
        command!(name, type Part => Part::read(bytes).map(Self::from), _ => None)
    }
}
```

`cargo fmt` does not find modules that are declared only in generated code. Format them with
`rustfmt --edition 2024 <file>` (see the guide).

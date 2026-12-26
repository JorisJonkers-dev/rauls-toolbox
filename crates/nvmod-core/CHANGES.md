# Changes of the files of an Instance

One part for each version of the schemas in `schemas/`, the newest first. Each line names what it is about as `cargo xtask contracts` prints it.

## `nvmod-instance.json`, version 3

- `instance.v3.json#/properties/game`: the file says which game the Instance is for. An Instance of New Vegas leaves it out and is still written as version 2, byte for byte as before. One of Fallout 3 is version 3, so a program from before refuses it and does not take it for New Vegas.

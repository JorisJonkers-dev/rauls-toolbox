# nvdata-script-compile

The text of a script of Fallout 3 or New Vegas becomes a program: the plain language, without what the script extender adds to it.

Part of the `nvdata` family (file formats). GPL-3.0-only. The result is the `Program` of [`nvdata-script`](../nvdata-script/), the same that its decoder gives for a compiled script, so what runs or shows one takes the other without a change. What a program does not hold stands beside it: the name of the script, its variables, and its list of forms and `ref` variables.

## Role

`domain`, and `parser = true`. It opens no file.

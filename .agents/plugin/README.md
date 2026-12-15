<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Plugin

The skills of this repository, packaged so that sessions in other repositories can install
them:

```
/plugin marketplace add JorisJonkers-dev/rauls-toolbox
```

The plugin holds no copies. `plugin.json` points at `.agents/skills/` and `.agents/agents/`, so
the source stays in one place.

The two JSON files follow the plugin format as understood on 2026-12-13. The format is verified,
and the files corrected if needed, when the repository is published and the install is tried
for the first time. `cargo xtask agents sync` places `marketplace.json` at
`.claude-plugin/marketplace.json` in the repository root for tools that look there.

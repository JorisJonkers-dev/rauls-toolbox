# raul-ui-service

The service seam of the Toolbox window: a `Service` trait whose real implementation (`CliService`) runs the command line of the old Toolbox (`raul-cli-legacy`) in this process and reads its `--json` output, a scripted fake, the direct jobs of the Components, the app-wide change bus, and the registry that ties every window action to the command line that does the same. No window toolkit is used here.

The benchmark, stability sweep and location-picture jobs (`benchmark`, `stability`, `pictures`) run the scene library of the engine fork, which is not in this repository. They sit behind the `scene` feature, which does not build yet.

Role: seeded. Seeded from the old `rauls-trusty-toolbox` repository (ledger `ports/ledger/rauls-trusty-toolbox/raul-ui-service.toml`). See [docs/components/raul.md](../../docs/components/raul.md).

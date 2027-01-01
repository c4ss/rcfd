# Studio capability inventory

This page lists what the rcfd engine can do, read from the engine itself (F-824, [ADR 0800](adr/0800-electron-studio-roadmap.md)):
every service method, MCP tool, CLI command and option, case-schema key and monitor format key. Guardrail G15, which held
each of them to a way in by hand, was retired on 2026-11-26 ([ADR 0803](adr/0803-the-studio-as-claudes-canvas-record.md));
its map went with ADR 0808 (F-981). The Studio is the canvas Claude drives (G23 of the [Studio guardrails](studio-guardrails.md)),
and every capability is reached through the engine's own interfaces (G16).

The page is generated; do not edit it. `npm run capabilities` in `apps/studio-web` asks the binaries (`rcfd serve --stdio`
for `service.info` and `settings.schema`, `rcfd-mcp` for its MCP `tools/list` with and without `--project`, and the
`--help` of `rcfd`, `rcfd-runner` and `rcfd-mcp`), writes `apps/studio-web/capabilities/inventory.json`, and writes this
page from it. The Studio's unit tests (`tests/unit/capabilities.spec.ts`, run by `npm test`) fail when this page is not
the generated one and when the inventory differs from the engine (that last check is skipped, with the reason, when no
`rcfd` binary is found).

Engine read: rcfd 0.1.0, service protocol rcfd-service/1 version 1.1, MCP server rcfd 0.1.0 (MCP protocol 2025-06-18).

A case key stands for every value of its enumeration (the solver options of that key, listed in the inventory). A CLI
option is listed under its command.

## Service methods

- `cosim.advance`
- `cosim.checkpoint`
- `cosim.describe`
- `cosim.forces`
- `cosim.list`
- `cosim.open`
- `cosim.restore`
- `cosim.time`
- `design.compare`
- `design.create_study`
- `design.create_variant`
- `design.evaluate`
- `design.get_metrics`
- `design.ledger_append`
- `design.ledger_export`
- `design.ledger_query`
- `design.ledger_rerun_check`
- `design.list_study`
- `design.propose`
- `design.record`
- `design.run_map`
- `design.run_study`
- `events.poll`
- `field.export_vtk`
- `field.grid`
- `field.sample`
- `field.slice`
- `field.stats`
- `journal.get`
- `journal.replay`
- `log.tail`
- `mesh.check`
- `mesh.inflate`
- `mesh.partition`
- `monitors.get`
- `panel.snapshot`
- `particles.report`
- `render.glb`
- `render.png`
- `report.export`
- `reports.get`
- `run.check`
- `run.headless`
- `run.initialize`
- `run.pause`
- `run.resume`
- `run.start`
- `run.status`
- `run.step`
- `run.stop`
- `run.wait`
- `service.info`
- `session.close`
- `session.create`
- `session.list`
- `settings.get`
- `settings.remove`
- `settings.schema`
- `settings.set`
- `settings.validate`
- `status.read`
- `workflow.create`
- `workflow.delete`
- `workflow.get`
- `workflow.insert`
- `workflow.list`
- `workflow.load`
- `workflow.run`
- `workflow.save`

## MCP tools

- `build_mesh`
- `cancel_run`
- `case_facts`
- `change_scene`
- `check_case_headless`
- `check_case_mesh`
- `check_mesh`
- `close_window`
- `compare_runs`
- `create_case`
- `create_project`
- `create_workflow`
- `define_region`
- `derive_picture`
- `design_compare_variants`
- `design_create_study`
- `design_create_variant`
- `design_evaluate`
- `design_get_metrics`
- `design_ledger_append`
- `design_ledger_export`
- `design_ledger_query`
- `design_ledger_rerun_check`
- `design_list_study`
- `design_propose`
- `design_record`
- `design_run_operating_map`
- `design_run_study`
- `design_sobol`
- `design_uq`
- `edit_case`
- `edit_workflow`
- `empty_trash`
- `export_view`
- `export_vtk`
- `field_summary`
- `get_field_stats`
- `get_residuals`
- `get_setting`
- `hash_project_file`
- `import_mesh`
- `inspect_mesh`
- `list_cases`
- `list_changes`
- `list_features`
- `list_meshes`
- `list_runs`
- `list_sites`
- `list_trash`
- `list_windows`
- `list_workflow_tasks`
- `load_mesh`
- `migrate_case`
- `new_case`
- `open_window`
- `pause_run`
- `place_probe`
- `play`
- `preview_mesh`
- `project_info`
- `read_feed`
- `read_metrics`
- `read_project_file`
- `read_residuals`
- `read_status_stream`
- `read_view`
- `refine_case_mesh`
- `render_field`
- `render_image`
- `restore_trash`
- `resume_run`
- `run`
- `run_headless`
- `run_status`
- `run_workflow_task`
- `runner_config`
- `sample_field`
- `seek`
- `set_feature`
- `set_runner_config`
- `set_setting`
- `show_view`
- `solid_check`
- `solid_run`
- `start_run`
- `status`
- `take_control`
- `trash_case`
- `trash_results`
- `trash_run`
- `validate_case`
- `wait_run`
- `write_note`

## CLI commands

- `rcfd acoustics`
- `rcfd call`
- `rcfd cases`
- `rcfd check`
- `rcfd check-mesh`
- `rcfd convert`
- `rcfd data list`
- `rcfd data provenance`
- `rcfd data verify`
- `rcfd duct-modes`
- `rcfd fwh`
- `rcfd help`
- `rcfd inflate`
- `rcfd map`
- `rcfd partition`
- `rcfd post`
- `rcfd post derive`
- `rcfd project budget`
- `rcfd project build-mesh`
- `rcfd project empty-trash`
- `rcfd project estimate`
- `rcfd project hash`
- `rcfd project init`
- `rcfd project mesh-making`
- `rcfd project migrate-case`
- `rcfd project refuse`
- `rcfd project release`
- `rcfd project requests`
- `rcfd project restore`
- `rcfd project run-state`
- `rcfd project sample`
- `rcfd project trash`
- `rcfd project trash-list`
- `rcfd project window-answer`
- `rcfd project window-change`
- `rcfd project window-close`
- `rcfd project window-control`
- `rcfd project window-follow`
- `rcfd project window-list`
- `rcfd project window-open`
- `rcfd project window-pin`
- `rcfd project window-play`
- `rcfd project window-probe`
- `rcfd project window-seek`
- `rcfd reactor`
- `rcfd restart`
- `rcfd run`
- `rcfd sample`
- `rcfd schema`
- `rcfd serve`
- `rcfd shape`
- `rcfd site check`
- `rcfd site list`
- `rcfd solid`
- `rcfd split`
- `rcfd study`
- `rcfd validate`
- `rcfd version`
- `rcfd workflow run`
- `rcfd workflow show`
- `rcfd workflow templates`
- `rcfd-mcp`
- `rcfd-runner cancel`
- `rcfd-runner config`
- `rcfd-runner config set`
- `rcfd-runner ensure`
- `rcfd-runner list`
- `rcfd-runner pause`
- `rcfd-runner rerun`
- `rcfd-runner resume`
- `rcfd-runner serve`
- `rcfd-runner shutdown`
- `rcfd-runner site`
- `rcfd-runner site check`
- `rcfd-runner site list`
- `rcfd-runner start`
- `rcfd-runner status`
- `rcfd-runner wait`

## CLI options

The commands with options:

- `rcfd`
- `rcfd acoustics`
- `rcfd call`
- `rcfd cases`
- `rcfd check`
- `rcfd check-mesh`
- `rcfd convert`
- `rcfd data list`
- `rcfd data provenance`
- `rcfd data verify`
- `rcfd duct-modes`
- `rcfd fwh`
- `rcfd inflate`
- `rcfd map`
- `rcfd partition`
- `rcfd post`
- `rcfd post derive`
- `rcfd project budget`
- `rcfd project build-mesh`
- `rcfd project empty-trash`
- `rcfd project estimate`
- `rcfd project init`
- `rcfd project mesh-making`
- `rcfd project migrate-case`
- `rcfd project restore`
- `rcfd project sample`
- `rcfd project trash`
- `rcfd project window-answer`
- `rcfd project window-change`
- `rcfd project window-close`
- `rcfd project window-control`
- `rcfd project window-follow`
- `rcfd project window-open`
- `rcfd project window-pin`
- `rcfd project window-play`
- `rcfd project window-probe`
- `rcfd project window-seek`
- `rcfd reactor`
- `rcfd restart`
- `rcfd run`
- `rcfd sample`
- `rcfd schema`
- `rcfd serve`
- `rcfd shape`
- `rcfd site check`
- `rcfd site list`
- `rcfd solid`
- `rcfd split`
- `rcfd study`
- `rcfd version`
- `rcfd workflow run`
- `rcfd workflow show`
- `rcfd-mcp`
- `rcfd-runner`
- `rcfd-runner config set`
- `rcfd-runner ensure`
- `rcfd-runner rerun`
- `rcfd-runner site`
- `rcfd-runner site check`
- `rcfd-runner site list`
- `rcfd-runner start`
- `rcfd-runner wait`

## Case schema keys

The sections:

- `boundaries`
- `chain`
- `chemistry`
- `components`
- `compressible`
- `connectors`
- `convergence`
- `cosim`
- `decomposition`
- `dynamic_mesh`
- `electric`
- `energy`
- `expressions`
- `fluid`
- `initial`
- `iteration_means`
- `limits`
- `linear_solver`
- `mesh`
- `mixing_plane`
- `motions`
- `multiphase`
- `output`
- `particles`
- `phase_change`
- `physics`
- `postprocessing`
- `properties`
- `radiation`
- `regions`
- `registers`
- `reports`
- `restart`
- `rheology`
- `scalars`
- `solid`
- `solids`
- `solver`
- `sources`
- `species`
- `statistics`
- `study`
- `tables`
- `thermal_interfaces`
- `title`
- `turbulence`
- `udf`
- `zone_sources`

## Monitor format keys

- `format`
- `series.*.unit`
- `series.*.x`
- `series.*.y`
- `version`
- `x_label`

## What the inventory leaves out

- The bulk data methods `data.*` (protocol 1.2, ADR 0350): they exist only in a service that an embedding program
  switches on, and `rcfd serve` does not, so `service.info` does not list them. F-804 is their Studio item.
- The co-simulation participants that `rcfd serve --cosim <case>` hosts: the `cosim.*` methods are listed, the
  participants depend on a case.
- `rcfd-studio` and `rcfd-gui`: removed on 2026-11-16 (G14, F-449); they were not engine capabilities.
- The arguments of each MCP tool and service method (their input schemas): the tool or method is the capability.
- Exit codes, event kinds of `events.poll` and error codes: the engine prints or documents them but has no list to read.

## Engine-side gaps (proposals under G4)

G4 lets the engine grow only by addition. None of these is needed for the inventory to be complete today; each would
make it less fragile, and each needs its own ADR and the maintainer before any Rust changes:

1. A machine-readable command list. `rcfd <command> --help` prints the whole help, not the command's, and no command
   prints the list as data, so the generator parses the help text by its layout (a four-space indent opens a command).
   Proposal: a new `rcfd help --json` (and the same in `rcfd-runner` and `rcfd-mcp`) that prints every command with its
   usage and options; the help text stays byte for byte.
2. Opt-in method groups. `service.info` lists only the methods that are on. Proposal: an additive member (for example
   `optional_methods`) naming the groups an embedding program can switch on (`data.*`), so the inventory can list them.
3. The project-mode tool list. `rcfd-mcp` lists its project tools only when started on a project folder, so the
   generator writes a scratch `rcfd-project.json`. Proposal: `rcfd-mcp --list-tools [--project]` printing `tools/list`
   with no folder.

## Where to go next

- [Studio guardrails](studio-guardrails.md): G16 and G23.
- [Service protocol](service-protocol.md), [MCP tools](mcp-tools.md) and [case schema](case-schema.md): what each capability does.

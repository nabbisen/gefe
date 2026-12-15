# Traced Tests

*This page is generated from the trace lines of the tests. It is not edited by hand.*

A test names what it shows, in a comment directly above it:

```rust
// trace: ENG-09 INV-05 TH-24 LIM-population
#[test]
fn the_first_individual_never_gets_worse() { /* ... */ }
```

A name is one of four kinds:

| Kind | Form | Defined in |
|---|---|---|
| A requirement | Its row, such as `ENG-09` | [Requirements](requirements.md) |
| A threat | Its number, such as `TH-24` | [Threat Model](../design/threat-model.md) |
| An invariant | `INV-01` to `INV-12`, in the order of the list | [Core Model](../design/core-model.md#invariants) |
| A limit | The trace name that the RFC of its milestone gives it, such as `LIM-population` | The RFCs, through the [RFC index](https://github.com/nabbisen/gefe/blob/main/rfcs/README.md) |

A line stands above one test, or above a group of tests: a module, or a block of property tests. Nothing but attributes and comments may come between. A line with a name that does not exist is an error, and so is a line above a helper, above a test that is ignored, or above a test that a flag can leave out. A test that only the interpreter leaves out runs with every change, and counts. The generator of this page refuses a line that is wrong, so a page that exists was built from lines that hold.

The tests of the gate scripts name what they show in the same way, with `# trace:` above a test function or a class of them. A test method of a class is listed as `Class.method`.

**What this page shows, and what it does not.** It shows which tests say that they show a row, a threat, an invariant or a limit. It does not show that they do, or that they are enough: that is read in the review of each unit of work, and at the end of each milestone. A name without a test is no finding by itself before its milestone is built.

| | Count |
|---|---|
| Tests that a trace line names | 83 |
| Trace lines | 9 |
| Source files read | 30 |
| Of 317 requirements, named by a test | 6 |
| Of 49 threats, named by a test | 3 |
| Of 12 invariants, named by a test | 0 |
| Of 8 limits, named by a test | 0 |

## Requirements

| Name | Tests | Where |
|---|---|---|
| ARC-04 | 12 | `tools/checks/test_dependency_rules.py`: `DependencyRules.test_the_workspace_as_designed_is_accepted`, `DependencyRules.test_an_edge_between_engine_and_representation_is_refused_as_a_normal_dependency`, `DependencyRules.test_the_same_edge_is_refused_as_a_development_dependency`, `DependencyRules.test_the_same_edge_is_refused_as_a_build_dependency`, `DependencyRules.test_the_math_crate_depends_on_nothing`, `DependencyRules.test_a_representation_does_not_reach_the_math_crate_around_the_vocabulary`, `DependencyRules.test_nothing_depends_on_a_helper_package`, `DependencyRules.test_a_helper_does_not_depend_on_another_helper`, `DependencyRules.test_a_package_that_the_rules_do_not_know_is_refused`, `DependencyRules.test_a_crate_that_was_not_admitted_is_refused`, `DependencyRules.test_a_crate_that_is_admitted_for_tests_is_refused_at_run_time`, `DependencyRules.test_a_crate_that_is_admitted_for_tests_is_accepted_there` |
| REP-13 | 1 | `tools/checks/test_lints.py`: `test_every_hidden_input_is_refused` |
| TEL-04 | 1 | `tools/checks/test_lints.py`: `test_every_printing_macro_is_refused` |
| SAF-16 | 1 | `tools/checks/test_lints.py`: `test_unsafe_code_is_refused` |
| QLT-04 | 4 | `tools/checks/test_built_tree.py`: `BuiltTree.test_a_tree_of_packages_of_the_workspace_is_accepted`, `BuiltTree.test_a_crate_of_the_core_layer_that_is_built_with_a_package_from_outside_is_refused`, `BuiltTree.test_what_only_tests_use_is_not_in_the_built_tree`, `BuiltTree.test_a_workspace_without_its_lock_file_cannot_be_checked` |
| QLT-07 | 18 | `tools/checks/test_manifests.py`: `Manifests.test_the_workspace_as_designed_is_accepted`, `Manifests.test_a_package_that_does_not_inherit_the_lints_is_refused`, `Manifests.test_a_package_with_lints_of_its_own_is_refused`, `Manifests.test_a_package_that_could_be_published_is_refused`, `Manifests.test_a_build_script_is_refused`, `Manifests.test_a_procedural_macro_is_refused`, `Manifests.test_a_cargo_feature_is_refused`, `Manifests.test_a_version_of_its_own_is_refused`, `Manifests.test_an_edition_of_its_own_is_refused`, `Manifests.test_a_requirement_between_crates_of_gefe_that_is_not_exact_is_refused`, `Manifests.test_a_dependency_on_a_crate_of_gefe_without_its_path_is_refused`, `Manifests.test_a_default_feature_is_refused`, `Manifests.test_a_named_feature_without_the_defaults_is_accepted`, `Manifests.test_a_reference_crate_that_is_not_pinned_is_refused`, `Manifests.test_a_reference_crate_that_is_pinned_is_accepted`, `Manifests.test_a_dependency_from_a_repository_is_refused`, `Manifests.test_a_path_outside_the_workspace_is_refused`, `Manifests.test_a_requirement_that_accepts_anything_is_refused` |

## Threats

| Name | Tests | Where |
|---|---|---|
| TH-32 | 40 | `tools/checks/test_built_tree.py`: `BuiltTree.test_a_tree_of_packages_of_the_workspace_is_accepted`, `BuiltTree.test_a_crate_of_the_core_layer_that_is_built_with_a_package_from_outside_is_refused`, `BuiltTree.test_what_only_tests_use_is_not_in_the_built_tree`, `BuiltTree.test_a_workspace_without_its_lock_file_cannot_be_checked`; `tools/checks/test_dependency_rules.py`: `DependencyRules.test_the_workspace_as_designed_is_accepted`, `DependencyRules.test_an_edge_between_engine_and_representation_is_refused_as_a_normal_dependency`, `DependencyRules.test_the_same_edge_is_refused_as_a_development_dependency`, `DependencyRules.test_the_same_edge_is_refused_as_a_build_dependency`, `DependencyRules.test_the_math_crate_depends_on_nothing`, `DependencyRules.test_a_representation_does_not_reach_the_math_crate_around_the_vocabulary`, `DependencyRules.test_nothing_depends_on_a_helper_package`, `DependencyRules.test_a_helper_does_not_depend_on_another_helper`, `DependencyRules.test_a_package_that_the_rules_do_not_know_is_refused`, `DependencyRules.test_a_crate_that_was_not_admitted_is_refused`, `DependencyRules.test_a_crate_that_is_admitted_for_tests_is_refused_at_run_time`, `DependencyRules.test_a_crate_that_is_admitted_for_tests_is_accepted_there`; `tools/checks/test_lock_file.py`: `LockFile.test_a_committed_lock_file_that_agrees_with_the_manifests_is_accepted`, `LockFile.test_a_missing_lock_file_is_refused`, `LockFile.test_a_lock_file_that_is_not_committed_is_refused`, `LockFile.test_a_lock_file_that_differs_from_the_commit_is_refused`, `LockFile.test_a_lock_file_that_does_not_agree_with_the_manifests_is_refused`, `LockFile.test_reading_the_workspace_leaves_the_lock_file_as_it_is`; `tools/checks/test_manifests.py`: `Manifests.test_the_workspace_as_designed_is_accepted`, `Manifests.test_a_package_that_does_not_inherit_the_lints_is_refused`, `Manifests.test_a_package_with_lints_of_its_own_is_refused`, `Manifests.test_a_package_that_could_be_published_is_refused`, `Manifests.test_a_build_script_is_refused`, `Manifests.test_a_procedural_macro_is_refused`, `Manifests.test_a_cargo_feature_is_refused`, `Manifests.test_a_version_of_its_own_is_refused`, `Manifests.test_an_edition_of_its_own_is_refused`, `Manifests.test_a_requirement_between_crates_of_gefe_that_is_not_exact_is_refused`, `Manifests.test_a_dependency_on_a_crate_of_gefe_without_its_path_is_refused`, `Manifests.test_a_default_feature_is_refused`, `Manifests.test_a_named_feature_without_the_defaults_is_accepted`, `Manifests.test_a_reference_crate_that_is_not_pinned_is_refused`, `Manifests.test_a_reference_crate_that_is_pinned_is_accepted`, `Manifests.test_a_dependency_from_a_repository_is_refused`, `Manifests.test_a_path_outside_the_workspace_is_refused`, `Manifests.test_a_requirement_that_accepts_anything_is_refused` |
| TH-39 | 1 | `tools/checks/test_lints.py`: `test_every_reading_of_a_clock_is_refused` |
| TH-49 | 39 | `tools/checks/test_workflows.py`: `Workflows.test_a_workflow_of_the_kind_that_gefe_uses_is_accepted`, `Workflows.test_an_action_that_is_named_by_a_tag_is_refused`, `Workflows.test_an_action_that_is_named_by_a_branch_is_refused`, `Workflows.test_an_action_that_is_named_by_a_short_commit_is_refused`, `Workflows.test_an_action_of_somebody_else_is_refused_also_when_it_is_pinned`, `Workflows.test_a_step_that_runs_a_container_is_refused`, `Workflows.test_a_workflow_without_its_permissions_is_refused`, `Workflows.test_a_token_that_may_write_is_refused`, `Workflows.test_a_second_permission_is_refused`, `Workflows.test_a_job_that_gives_itself_more_is_refused`, `Workflows.test_a_secret_is_refused`, `Workflows.test_a_trigger_that_runs_code_from_outside_with_rights_is_refused`, `Workflows.test_a_runner_that_is_named_as_the_latest_is_refused`, `Workflows.test_a_runner_of_the_matrix_that_is_named_as_the_latest_is_refused`, `Workflows.test_a_runner_from_a_matrix_that_has_no_such_list_is_refused`, `Workflows.test_a_runner_that_is_a_list_of_labels_is_refused`, `Workflows.test_a_toolchain_that_is_installed_by_its_number_is_refused`, `Workflows.test_a_toolchain_that_is_installed_by_the_name_of_its_channel_is_refused`, `Workflows.test_a_tool_that_is_installed_at_a_number_is_refused`, `Workflows.test_a_version_in_the_input_of_an_action_is_refused`, `Workflows.test_a_tool_that_is_installed_without_its_lock_file_is_refused`, `Workflows.test_a_tool_that_is_installed_at_no_version_is_refused`, `Workflows.test_a_component_for_a_toolchain_that_is_not_named_is_refused`, `Workflows.test_a_step_that_checks_something_without_the_gate_is_refused`, `Workflows.test_a_step_that_runs_the_tests_itself_is_refused`, `Workflows.test_a_second_command_behind_a_gate_is_refused`, `Workflows.test_a_gate_whose_failure_is_swallowed_is_refused`, `Workflows.test_a_foreign_line_among_the_lines_of_a_step_is_refused`, `Workflows.test_a_script_of_another_kind_is_refused`, `Workflows.test_a_step_with_a_shell_of_its_own_is_refused`, `Workflows.test_a_job_that_calls_another_workflow_is_refused`, `Workflows.test_a_tab_is_refused`, `Workflows.test_an_anchor_is_refused`, `Workflows.test_a_mapping_in_braces_is_refused`, `Workflows.test_a_folded_text_is_refused`, `Workflows.test_a_key_twice_is_refused`, `Workflows.test_an_empty_file_is_refused`, `Workflows.test_a_folder_without_workflows_is_accepted`, `Workflows.test_the_files_of_the_folder_are_read` |

## Invariants

None yet.

## Limits

None yet.

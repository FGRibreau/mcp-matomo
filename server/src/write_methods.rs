//! Curated write-method definitions (create / update / delete) for Matomo modules
//! that the introspection path never surfaces.
//!
//! Every read tool the server exposes comes from `API.getReportMetadata`, which lists
//! only **report** methods. Mutating methods such as `Goals.addGoal` or
//! `Funnels.updateFunnel` are not reports, so they never become tools. This module
//! declares them explicitly, with typed parameter schemas, so they can be injected
//! into the OpenAPI spec — but ONLY when write mode is enabled
//! (`--enable-writes` / `MCP_MATOMO_ENABLE_WRITES`).
//!
//! Scope is deliberately narrow (Goals + Funnels) rather than "every write method the
//! instance exposes": mutating tools are risky for an LLM to drive, so the destructive
//! surface (`SitesManager.deleteSite`, `UsersManager.deleteUser`, …) is intentionally
//! left out. Declaring the contract explicitly is also more reliable than scraping
//! write-method signatures out of the HTML API reference at runtime.

use crate::types::{MatomoMethod, MatomoParameter, ParameterType};

fn param(name: &str, required: bool, ty: ParameterType, desc: &str) -> MatomoParameter {
    MatomoParameter {
        name: name.to_string(),
        required,
        param_type: ty,
        default_value: None,
        description: Some(desc.to_string()),
    }
}

fn method(
    module: &str,
    action: &str,
    description: &str,
    parameters: Vec<MatomoParameter>,
) -> MatomoMethod {
    MatomoMethod {
        name: format!("{}.{}", module, action),
        module: module.to_string(),
        action: action.to_string(),
        parameters,
        example_response: None,
        response_schema: None,
        description: Some(description.to_string()),
        category: Some(module.to_string()),
    }
}

/// All curated write methods, exposed only when write mode is enabled.
pub fn curated_write_methods() -> Vec<MatomoMethod> {
    let mut methods = goals_methods();
    methods.extend(funnels_methods());
    methods
}

/// Goals module — create / update / delete conversion goals (Matomo core).
fn goals_methods() -> Vec<MatomoMethod> {
    vec![
        method(
            "Goals",
            "addGoal",
            "Create a new conversion goal for a site. Returns the new goal id.",
            vec![
                param(
                    "idSite",
                    true,
                    ParameterType::Integer,
                    "The site ID the goal belongs to.",
                ),
                param(
                    "name",
                    true,
                    ParameterType::String,
                    "Human-readable goal name.",
                ),
                param(
                    "matchAttribute",
                    true,
                    ParameterType::String,
                    "What triggers the goal: url, title, file, external_website_url, manually, \
                     event_action, event_category, event_name, or visit_duration.",
                ),
                param(
                    "pattern",
                    true,
                    ParameterType::String,
                    "Pattern matched against the matchAttribute (e.g. a URL fragment). \
                     Pass an empty string when matchAttribute=manually.",
                ),
                param(
                    "patternType",
                    true,
                    ParameterType::String,
                    "How to match the pattern: contains, exact, or regex.",
                ),
                param(
                    "caseSensitive",
                    false,
                    ParameterType::Boolean,
                    "Case-sensitive matching. Default false.",
                ),
                param(
                    "revenue",
                    false,
                    ParameterType::Float,
                    "Revenue attributed to each conversion. Default 0.",
                ),
                param(
                    "allowMultipleConversionsPerVisit",
                    false,
                    ParameterType::Boolean,
                    "Count more than one conversion per visit. Default false.",
                ),
                param(
                    "description",
                    false,
                    ParameterType::String,
                    "Optional goal description.",
                ),
                param(
                    "useEventValueAsRevenue",
                    false,
                    ParameterType::Boolean,
                    "Use the event value as the conversion revenue. Default false.",
                ),
            ],
        ),
        method(
            "Goals",
            "updateGoal",
            "Update an existing conversion goal.",
            vec![
                param(
                    "idSite",
                    true,
                    ParameterType::Integer,
                    "The site ID the goal belongs to.",
                ),
                param(
                    "idGoal",
                    true,
                    ParameterType::Integer,
                    "The id of the goal to update.",
                ),
                param(
                    "name",
                    true,
                    ParameterType::String,
                    "Human-readable goal name.",
                ),
                param(
                    "matchAttribute",
                    true,
                    ParameterType::String,
                    "What triggers the goal (see addGoal).",
                ),
                param(
                    "pattern",
                    true,
                    ParameterType::String,
                    "Pattern matched against the matchAttribute.",
                ),
                param(
                    "patternType",
                    true,
                    ParameterType::String,
                    "contains, exact, or regex.",
                ),
                param(
                    "caseSensitive",
                    false,
                    ParameterType::Boolean,
                    "Case-sensitive matching. Default false.",
                ),
                param(
                    "revenue",
                    false,
                    ParameterType::Float,
                    "Revenue per conversion. Default 0.",
                ),
                param(
                    "allowMultipleConversionsPerVisit",
                    false,
                    ParameterType::Boolean,
                    "Count multiple conversions per visit. Default false.",
                ),
                param(
                    "description",
                    false,
                    ParameterType::String,
                    "Optional goal description.",
                ),
                param(
                    "useEventValueAsRevenue",
                    false,
                    ParameterType::Boolean,
                    "Use the event value as revenue. Default false.",
                ),
            ],
        ),
        method(
            "Goals",
            "deleteGoal",
            "Delete a conversion goal (soft delete).",
            vec![
                param(
                    "idSite",
                    true,
                    ParameterType::Integer,
                    "The site ID the goal belongs to.",
                ),
                param(
                    "idGoal",
                    true,
                    ParameterType::Integer,
                    "The id of the goal to delete.",
                ),
            ],
        ),
    ]
}

/// Funnels module (Funnels plugin) — upsert / delete conversion funnels.
/// These tools only work when the Funnels plugin is installed on the instance.
fn funnels_methods() -> Vec<MatomoMethod> {
    vec![
        method(
            "Funnels",
            "updateFunnel",
            "Create or update a funnel (upsert). Requires the Funnels plugin on the instance.",
            vec![
                param(
                    "idFunnel",
                    true,
                    ParameterType::Integer,
                    "The funnel id to upsert. For a goal-attached funnel this is the goal id.",
                ),
                param(
                    "idSite",
                    true,
                    ParameterType::Integer,
                    "The site ID the funnel belongs to.",
                ),
                param(
                    "name",
                    true,
                    ParameterType::String,
                    "Human-readable funnel name.",
                ),
                param(
                    "steps",
                    true,
                    ParameterType::String,
                    "JSON-encoded array of funnel steps, each { name, pattern, pattern_type }.",
                ),
                param(
                    "goalId",
                    false,
                    ParameterType::Integer,
                    "Optional goal id the funnel is attached to.",
                ),
                param(
                    "active",
                    false,
                    ParameterType::Boolean,
                    "Whether the funnel is active. Default false.",
                ),
                param(
                    "strictMode",
                    false,
                    ParameterType::Boolean,
                    "Enforce strict step ordering. Default false.",
                ),
                param(
                    "stepTimeLimit",
                    false,
                    ParameterType::Integer,
                    "Max seconds allowed between steps (0 = no limit). Default 0.",
                ),
            ],
        ),
        method(
            "Funnels",
            "deleteFunnel",
            "Delete a funnel. Requires the Funnels plugin on the instance.",
            vec![
                param(
                    "idSite",
                    true,
                    ParameterType::Integer,
                    "The site ID the funnel belongs to.",
                ),
                param(
                    "idFunnel",
                    true,
                    ParameterType::Integer,
                    "The id of the funnel to delete.",
                ),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::append_write_methods;
    use crate::openapi::{Info, OpenApiSpec, Server};
    use indexmap::IndexMap;
    use proptest::prelude::*;

    fn empty_spec() -> OpenApiSpec {
        OpenApiSpec {
            openapi: "3.0.3".to_string(),
            info: Info {
                title: "test".to_string(),
                description: None,
                version: "1.0".to_string(),
            },
            servers: vec![Server {
                url: "http://localhost".to_string(),
                description: None,
            }],
            paths: IndexMap::new(),
            components: None,
            tags: None,
        }
    }

    #[test]
    fn curated_set_covers_goals_and_funnels() {
        let names: Vec<String> = curated_write_methods()
            .iter()
            .map(|m| m.name.clone())
            .collect();
        for expected in [
            "Goals.addGoal",
            "Goals.updateGoal",
            "Goals.deleteGoal",
            "Funnels.updateFunnel",
            "Funnels.deleteFunnel",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing curated write method {expected}"
            );
        }
    }

    #[test]
    fn injected_write_methods_become_tools_with_correct_module_action() {
        let mut spec = empty_spec();
        append_write_methods(&mut spec, &curated_write_methods());
        let tools = spec.extract_tools();
        let by_name: std::collections::HashMap<_, _> =
            tools.iter().map(|t| (t.name.clone(), t)).collect();

        let add = by_name
            .get("Goals_addGoal")
            .expect("Goals_addGoal tool missing");
        assert_eq!(add.module, "Goals");
        assert_eq!(add.action, "addGoal");
        for req in ["idSite", "name", "matchAttribute", "pattern", "patternType"] {
            assert!(
                add.parameters.iter().any(|p| p.name == req && p.required),
                "addGoal missing required param {req}"
            );
        }

        let upf = by_name
            .get("Funnels_updateFunnel")
            .expect("Funnels_updateFunnel tool missing");
        assert_eq!(upf.module, "Funnels");
        assert_eq!(upf.action, "updateFunnel");
        assert!(upf
            .parameters
            .iter()
            .any(|p| p.name == "steps" && p.required));
    }

    #[test]
    fn all_write_tool_names_under_64_chars() {
        let mut spec = empty_spec();
        append_write_methods(&mut spec, &curated_write_methods());
        for t in spec.extract_tools() {
            assert!(
                t.name.len() < OpenApiSpec::MAX_TOOL_NAME_LENGTH,
                "tool name too long: {}",
                t.name
            );
        }
    }

    #[test]
    fn injection_is_idempotent_and_never_clobbers_existing_paths() {
        let mut spec = empty_spec();
        append_write_methods(&mut spec, &curated_write_methods());
        let after_first = spec.paths.len();
        // Re-injecting the same methods must not duplicate paths (collision guard).
        append_write_methods(&mut spec, &curated_write_methods());
        assert_eq!(
            spec.paths.len(),
            after_first,
            "re-injecting write methods duplicated paths"
        );
    }

    proptest! {
        /// Invariant: for any module/action (no underscore in the module, matching real
        /// Matomo naming), a curated method injected into the spec round-trips back to
        /// the same (module, action) through extract_tools' operation_id parsing.
        #[test]
        fn operation_id_roundtrips_module_action(
            module in "[A-Za-z][A-Za-z0-9]{0,20}",
            action in "[A-Za-z][A-Za-z0-9]{0,20}",
        ) {
            let m = method(&module, &action, "desc",
                vec![param("idSite", true, ParameterType::Integer, "site")]);
            let mut spec = empty_spec();
            append_write_methods(&mut spec, std::slice::from_ref(&m));
            let tools = spec.extract_tools();
            prop_assert_eq!(tools.len(), 1);
            prop_assert_eq!(&tools[0].module, &module);
            prop_assert_eq!(&tools[0].action, &action);
        }
    }
}

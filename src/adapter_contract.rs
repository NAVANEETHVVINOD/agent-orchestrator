use crate::Result;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

fn object<'a>(value: &'a Value, message: &str) -> Result<&'a serde_json::Map<String, Value>> {
    value.as_object().ok_or_else(|| message.into())
}

fn text<'a>(value: &'a Value, message: &str) -> Result<&'a str> {
    value
        .as_str()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| message.into())
}

fn identity<'a>(value: &'a Value, message: &str) -> Result<&'a str> {
    let value = text(value, message)?;
    if value.len() > 128
        || value.split('/').any(|part| {
            part.is_empty()
                || !part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_.:@-".contains(c))
                || !part
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphanumeric())
        })
    {
        return Err(message.into());
    }
    Ok(value)
}

fn revision<'a>(value: &'a Value, message: &str) -> Result<&'a str> {
    let value = text(value, message)?;
    if value.len() > 256 {
        return Err(message.into());
    }
    Ok(value)
}

fn list<'a>(value: &'a Value, message: &str) -> Result<&'a [Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| message.into())
}

fn string_list(
    value: &Value,
    maximum: usize,
    max_item_length: usize,
    required: bool,
    unique: bool,
) -> Result<Vec<&str>> {
    let values = list(value, "Expected an array")?;
    if values.len() > maximum || (required && values.is_empty()) {
        return Err("Invalid array length".into());
    }
    let mut output = Vec::with_capacity(values.len());
    let mut seen = HashSet::new();
    for item in values {
        let item = text(item, "Expected non-empty text")?;
        if item.len() > max_item_length || (unique && !seen.insert(item)) {
            return Err("Invalid or duplicate array item".into());
        }
        output.push(item);
    }
    Ok(output)
}

fn one_of<'a>(value: &'a Value, options: &[&str], message: &str) -> Result<&'a str> {
    let value = text(value, message)?;
    if options.contains(&value) {
        Ok(value)
    } else {
        Err(message.into())
    }
}

fn exact_fields(value: &Value, fields: &[&str], message: &str) -> Result<()> {
    let map = object(value, message)?;
    if map.len() != fields.len() || fields.iter().any(|field| !map.contains_key(*field)) {
        return Err(message.into());
    }
    Ok(())
}

fn valid_relative_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains(':') {
        return false;
    }
    let segments: Vec<_> = path.split('/').collect();
    if segments.is_empty() || segments.len() > 32 {
        return false;
    }
    segments.iter().enumerate().all(|(index, segment)| {
        if segment.is_empty() {
            return index + 1 == segments.len();
        }
        *segment != "."
            && *segment != ".."
            && !segment.ends_with(['.', ' '])
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    })
}

fn normalized(path: &str) -> &str {
    path.strip_suffix('/').unwrap_or(path)
}

fn contains_path(grant: &str, requested: &str, insensitive: bool) -> bool {
    let grant = normalized(grant);
    let requested = normalized(requested);
    if insensitive {
        let grant = grant.to_ascii_lowercase();
        let requested = requested.to_ascii_lowercase();
        requested == grant || requested.starts_with(&format!("{grant}/"))
    } else {
        requested == grant || requested.starts_with(&format!("{grant}/"))
    }
}

fn paths(scope: &Value, key: &str) -> Result<Vec<String>> {
    exact_fields(
        scope,
        &["read_paths", "write_paths"],
        "Invalid scope record",
    )?;
    let items = list(&scope[key], "Scope paths must be arrays")?;
    if items.len() > 128 {
        return Err("Too many paths in scope".into());
    }
    let mut seen = HashSet::new();
    items
        .iter()
        .map(|path| {
            let path = text(path, "Scope path must be text")?;
            if path.len() > 512 || !valid_relative_path(path) || !seen.insert(path) {
                return Err("Scope path is invalid or duplicated".into());
            }
            Ok(path.to_owned())
        })
        .collect()
}

/// Validate the host-neutral conformance bundle without performing host actions.
/// Reported worker checks remain unverified until a coordinator inspects or reruns them.
pub fn validate(bundle: &Value) -> Result<Value> {
    exact_fields(
        bundle,
        &[
            "format_version",
            "host_snapshot",
            "proposal",
            "assignment",
            "worker_result",
        ],
        "Invalid adapter bundle fields",
    )?;
    if bundle["format_version"] != 1 {
        return Err("Unsupported adapter contract version".into());
    }

    let snapshot = &bundle["host_snapshot"];
    exact_fields(
        snapshot,
        &[
            "host_id",
            "adapter_version",
            "actor",
            "source_revision",
            "filesystem_case",
            "observed_at",
            "expires_at",
            "capabilities",
        ],
        "Invalid host snapshot fields",
    )?;
    let host_id = identity(&snapshot["host_id"], "Host identity is missing")?;
    let adapter_version = text(&snapshot["adapter_version"], "Adapter version is missing")?;
    if adapter_version.len() > 32
        || adapter_version.split('.').count() != 3
        || !adapter_version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("Invalid adapter version".into());
    }
    let source_revision = revision(&snapshot["source_revision"], "Source revision is missing")?;
    let observed_at = text(
        &snapshot["observed_at"],
        "Snapshot observation time is missing",
    )?;
    let expires_at = text(&snapshot["expires_at"], "Snapshot expiry is missing")?;
    if !canonical_utc_timestamp(observed_at)
        || !canonical_utc_timestamp(expires_at)
        || observed_at >= expires_at
    {
        return Err("Invalid or reversed host snapshot freshness interval".into());
    }
    let insensitive = match text(
        &snapshot["filesystem_case"],
        "Filesystem case rule is missing",
    )? {
        "sensitive" => false,
        "insensitive" => true,
        _ => return Err("Invalid filesystem case rule".into()),
    };
    if snapshot["actor"]["authenticated"] != true {
        return Err("Host actor is not authenticated".into());
    }
    exact_fields(
        &snapshot["actor"],
        &["session_id", "authenticated"],
        "Invalid host actor fields",
    )?;
    let actor_id = identity(&snapshot["actor"]["session_id"], "Host actor is missing")?;
    let mut capabilities = HashMap::new();
    let capability_records = list(&snapshot["capabilities"], "Capabilities must be an array")?;
    if capability_records.len() > 128 {
        return Err("Too many capability records".into());
    }
    for capability in capability_records {
        exact_fields(
            capability,
            &[
                "id",
                "kind",
                "availability",
                "user_grant",
                "data_classification",
                "scope",
                "operations",
            ],
            "Invalid capability fields",
        )?;
        let id = identity(&capability["id"], "Capability ID is missing")?.to_owned();
        one_of(
            &capability["kind"],
            &["agent", "skill", "tool", "mcp"],
            "Invalid capability kind",
        )?;
        one_of(
            &capability["availability"],
            &["available", "unavailable", "unknown"],
            "Invalid capability availability",
        )?;
        one_of(
            &capability["user_grant"],
            &["granted", "denied", "pending", "not-required"],
            "Invalid capability grant state",
        )?;
        one_of(
            &capability["data_classification"],
            &["public", "internal", "confidential", "restricted"],
            "Invalid data classification",
        )?;
        for operation in string_list(&capability["operations"], 32, 128, false, true)? {
            let valid = operation.split('/').all(|part| {
                let item = json!(part);
                identity(&item, "Invalid capability operation").is_ok()
            });
            if !valid {
                return Err("Invalid capability operation".into());
            }
        }
        paths(&capability["scope"], "read_paths")?;
        paths(&capability["scope"], "write_paths")?;
        if capabilities.insert(id, capability).is_some() {
            return Err("Duplicate capability ID".into());
        }
    }

    let proposal = &bundle["proposal"];
    exact_fields(
        proposal,
        &["proposal_id", "source_revision", "tasks"],
        "Invalid proposal fields",
    )?;
    identity(&proposal["proposal_id"], "Proposal ID is invalid")?;
    if revision(
        &proposal["source_revision"],
        "Proposal source revision is missing",
    )? != source_revision
    {
        return Err("Proposal source revision is stale".into());
    }
    let mut tasks: HashMap<String, &Value> = HashMap::new();
    let proposed_tasks = list(&proposal["tasks"], "Proposal tasks must be an array")?;
    if proposed_tasks.is_empty() || proposed_tasks.len() > 256 {
        return Err("Invalid number of proposed tasks".into());
    }
    for task in proposed_tasks {
        exact_fields(
            task,
            &[
                "id",
                "title",
                "depends_on",
                "candidate_capability_ids",
                "scope",
                "acceptance_checks",
            ],
            "Invalid proposed task fields",
        )?;
        paths(&task["scope"], "read_paths")?;
        paths(&task["scope"], "write_paths")?;
        let id = identity(&task["id"], "Task ID is missing")?.to_owned();
        if text(&task["title"], "Task title is missing")?
            .chars()
            .count()
            > 256
        {
            return Err("Task title is too long".into());
        }
        string_list(&task["depends_on"], 256, 128, false, true)?;
        string_list(&task["candidate_capability_ids"], 32, 128, false, true)?;
        string_list(&task["acceptance_checks"], 32, 512, true, false)?;
        if tasks.insert(id, task).is_some() {
            return Err("Duplicate proposed task ID".into());
        }
    }
    for task in tasks.values() {
        for dependency in list(&task["depends_on"], "Task dependencies must be an array")? {
            let dependency = identity(dependency, "Task dependency is invalid")?;
            if !tasks.contains_key(dependency) || task["id"] == dependency {
                return Err("Task dependency is unknown or self-referential".into());
            }
        }
        for candidate in list(
            &task["candidate_capability_ids"],
            "Candidate capabilities must be an array",
        )? {
            let candidate = identity(candidate, "Candidate capability ID is invalid")?;
            if !capabilities.contains_key(candidate) {
                return Err("Proposal refers to an undiscovered capability".into());
            }
        }
    }
    let mut indegree: HashMap<&str, usize> = tasks.keys().map(|id| (id.as_str(), 0)).collect();
    let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
    for task in tasks.values() {
        let task_id = text(&task["id"], "Task ID is invalid")?;
        for dependency in list(&task["depends_on"], "Task dependencies must be an array")? {
            let dependency = identity(dependency, "Task dependency is invalid")?;
            *indegree.get_mut(task_id).ok_or("Task ID is missing")? += 1;
            dependents.entry(dependency).or_default().push(task_id);
        }
    }
    let mut ready: Vec<_> = indegree
        .iter()
        .filter_map(|(id, count)| (*count == 0).then_some(*id))
        .collect();
    let mut visited = 0;
    while let Some(id) = ready.pop() {
        visited += 1;
        for dependent in dependents.get(id).into_iter().flatten() {
            let count = indegree
                .get_mut(dependent)
                .ok_or("Task dependency is missing")?;
            *count -= 1;
            if *count == 0 {
                ready.push(dependent);
            }
        }
    }
    if visited != tasks.len() {
        return Err("Proposal dependency graph contains a cycle".into());
    }
    let assignment = &bundle["assignment"];
    exact_fields(
        assignment,
        &[
            "assignment_id",
            "task_id",
            "host_id",
            "actor_session_id",
            "source_revision",
            "capability_ids",
            "scope",
            "allowed_operations",
            "acceptance_checks",
            "expires_at",
        ],
        "Invalid assignment fields",
    )?;
    identity(&assignment["assignment_id"], "Assignment ID is invalid")?;
    if identity(&assignment["host_id"], "Assignment host ID is invalid")? != host_id
        || identity(
            &assignment["actor_session_id"],
            "Assignment actor is invalid",
        )? != actor_id
    {
        return Err("Assignment host identity does not match snapshot".into());
    }
    if revision(
        &assignment["source_revision"],
        "Assignment source revision is missing",
    )? != source_revision
    {
        return Err("Assignment source revision is stale".into());
    }
    let assignment_expiry = text(&assignment["expires_at"], "Assignment expiry is missing")?;
    if !canonical_utc_timestamp(assignment_expiry) || assignment_expiry > expires_at {
        return Err("Assignment outlives its capability snapshot".into());
    }
    let task_id = identity(&assignment["task_id"], "Assignment task is missing")?;
    let task = tasks
        .get(task_id)
        .ok_or("Assignment task was not proposed")?;
    if assignment["scope"] != task["scope"]
        || assignment["acceptance_checks"] != task["acceptance_checks"]
    {
        return Err("Assignment changed the proposed scope or acceptance checks".into());
    }
    let assignment_caps = list(
        &assignment["capability_ids"],
        "Assignment capabilities must be an array",
    )?;
    string_list(&assignment["capability_ids"], 32, 128, true, true)?;
    let mut allowed_operations = HashSet::new();
    let candidate_ids: HashSet<&str> =
        string_list(&task["candidate_capability_ids"], 32, 128, false, true)?
            .into_iter()
            .collect();
    let mut selected_capabilities = Vec::new();
    for capability_id in assignment_caps {
        let id = identity(capability_id, "Assignment capability ID is invalid")?;
        if !candidate_ids.contains(id) {
            return Err("Assignment capability was not proposed for this task".into());
        }
        let capability = capabilities
            .get(id)
            .ok_or("Assignment capability is undiscovered")?;
        if capability["availability"] != "available"
            || !matches!(
                capability["user_grant"].as_str(),
                Some("granted" | "not-required")
            )
        {
            return Err("Assignment capability is unavailable or unauthorized".into());
        }
        selected_capabilities.push(*capability);
        for operation in string_list(&capability["operations"], 32, 128, false, true)? {
            let valid = operation.split('/').all(|part| {
                let item = json!(part);
                identity(&item, "Invalid capability operation").is_ok()
            });
            if !valid {
                return Err("Invalid capability operation".into());
            }
            allowed_operations.insert(operation.to_owned());
        }
    }
    string_list(&assignment["allowed_operations"], 32, 128, false, true)?;
    string_list(&assignment["acceptance_checks"], 32, 512, true, false)?;
    for key in ["read_paths", "write_paths"] {
        for path in paths(&assignment["scope"], key)? {
            let covered = selected_capabilities.iter().any(|capability| {
                paths(&capability["scope"], key).is_ok_and(|grants| {
                    grants
                        .iter()
                        .any(|grant| contains_path(grant, &path, insensitive))
                })
            });
            if !covered {
                return Err("Assignment exceeds capability path scope".into());
            }
        }
    }
    for operation in list(
        &assignment["allowed_operations"],
        "Assignment operations must be an array",
    )? {
        if !allowed_operations.contains(identity(operation, "Assignment operation is invalid")?) {
            return Err("Assignment operation is not granted by selected capability".into());
        }
    }

    let result = &bundle["worker_result"];
    exact_fields(
        result,
        &[
            "assignment_id",
            "worker_session_id",
            "source_revision",
            "artifacts",
            "checks",
            "findings",
            "uncertainty",
        ],
        "Invalid worker result fields",
    )?;
    if result["assignment_id"] != assignment["assignment_id"] {
        return Err("Worker result references another assignment".into());
    }
    if revision(
        &result["source_revision"],
        "Worker result source revision is missing",
    )? != assignment["source_revision"]
    {
        return Err("Worker result source revision does not match assignment".into());
    }
    identity(&result["worker_session_id"], "Worker session ID is invalid")?;
    let write_paths = paths(&assignment["scope"], "write_paths")?;
    for artifact in string_list(&result["artifacts"], 128, 512, false, true)? {
        if !valid_relative_path(artifact)
            || !write_paths
                .iter()
                .any(|grant| contains_path(grant, artifact, insensitive))
        {
            return Err("Worker artifact is outside assignment write scope".into());
        }
    }
    let checks = list(&result["checks"], "Worker checks must be an array")?;
    if checks.len() > 64 {
        return Err("Too many worker checks".into());
    }
    for check in checks {
        exact_fields(
            check,
            &["name", "reported_outcome", "source_revision"],
            "Invalid worker check fields",
        )?;
        if text(&check["name"], "Worker check name is missing")?
            .chars()
            .count()
            > 256
        {
            return Err("Worker check name is too long".into());
        }
        one_of(
            &check["reported_outcome"],
            &["passed", "failed", "skipped", "not-run", "unknown"],
            "Invalid reported check outcome",
        )?;
        revision(
            &check["source_revision"],
            "Worker check revision is missing",
        )?;
    }
    string_list(&result["findings"], 64, 2048, false, false)?;
    string_list(&result["uncertainty"], 64, 2048, false, false)?;
    Ok(json!({
        "record_validation": "passed",
        "execution_performed": false,
        "external_action_authorized": false,
        "reported_evidence_verified": false
    }))
}

fn canonical_utc_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return false;
    }
    let digits_only = bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| matches!(index, 4 | 7 | 10 | 13 | 16 | 19) || byte.is_ascii_digit());
    if !digits_only {
        return false;
    }
    let number = |start, end| value[start..end].parse::<u32>().ok();
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (
        number(0, 4),
        number(5, 7),
        number(8, 10),
        number(11, 13),
        number(14, 16),
        number(17, 19),
    ) else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    day > 0 && day <= month_days[(month - 1) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Value {
        serde_json::from_str(include_str!("../examples/adapter-contract.json")).unwrap()
    }

    #[test]
    fn synthetic_bundle_validates_without_claiming_dispatch_or_evidence() {
        let output = validate(&example()).unwrap();
        assert_eq!(output["record_validation"], "passed");
        assert_eq!(output["execution_performed"], false);
        assert_eq!(output["external_action_authorized"], false);
        assert_eq!(output["reported_evidence_verified"], false);
    }

    #[test]
    fn stale_or_unauthorized_dispatch_is_rejected() {
        let mut stale = example();
        stale["assignment"]["source_revision"] = json!("old-revision");
        assert!(validate(&stale).is_err());

        let mut denied = example();
        denied["host_snapshot"]["capabilities"][1]["user_grant"] = json!("denied");
        assert!(validate(&denied).is_err());
    }

    #[test]
    fn host_declared_not_required_grant_can_be_used() {
        let mut bundle = example();
        bundle["host_snapshot"]["capabilities"][1]["user_grant"] = json!("not-required");
        assert!(validate(&bundle).is_ok());
    }

    #[test]
    fn scope_and_result_artifacts_cannot_exceed_capability_grants() {
        let mut scope = example();
        scope["assignment"]["scope"]["write_paths"] = json!(["src/private/secret.rs"]);
        assert!(validate(&scope).is_err());

        let mut artifact = example();
        artifact["worker_result"]["artifacts"] = json!(["src/other.rs"]);
        assert!(validate(&artifact).is_err());
    }

    #[test]
    fn proposals_cannot_smuggle_authority_fields() {
        let mut proposal = example();
        proposal["proposal"]["authorized"] = json!(true);
        assert!(validate(&proposal).is_err());
    }

    #[test]
    fn proposal_cycles_and_assignments_outliving_snapshot_are_rejected() {
        let mut cycle = example();
        cycle["proposal"]["tasks"][0]["depends_on"] = json!(["review-example"]);
        assert!(validate(&cycle).is_err());

        let mut expired = example();
        expired["assignment"]["expires_at"] = json!("2099-12-24T09:10:00Z");
        assert!(validate(&expired).is_err());
    }

    #[test]
    fn invalid_enums_and_malformed_worker_reports_are_rejected() {
        let mut capability = example();
        capability["host_snapshot"]["capabilities"][1]["availability"] = json!("sometimes");
        assert!(validate(&capability).is_err());

        let mut report = example();
        report["worker_result"]["checks"][0]["reported_outcome"] = json!("verified");
        assert!(validate(&report).is_err());

        let mut invalid_date = example();
        invalid_date["host_snapshot"]["observed_at"] = json!("2026-99-99T99:99:99Z");
        assert!(validate(&invalid_date).is_err());
    }
}

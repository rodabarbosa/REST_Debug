//! req-0001 · RF-003 · RN-008 · RN-010 · RN-011 · CA-003 — Document-level
//! acceptance tests for the collection through the public API of
//! `rest_debug_core::collection`.
//!
//! Wave 1 observes "the collection file" as the TOML document produced by the
//! public `CollectionDoc` serializer. The T-025 cases below observe the real
//! write through `save_collection_doc`: byte-level isolation of siblings
//! (CA-011), a full disk round-trip (CA-003) and refusal of unsafe stems.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rest_debug_core::collection::{
    save_collection_doc, BodyKind, CollectionDoc, QueryParam, RequestBody, RequestDoc,
};
use rest_debug_core::error::SaveDocError;
use rest_debug_core::storage::{collection_file_path, write_atomic_file};
use rest_debug_core::SCHEMA_VERSION;

/// req-0001 · CA-003 — A minimal request document used by the cases.
fn request(id: &str, name: &str, order: u32) -> RequestDoc {
    RequestDoc {
        id: id.to_string(),
        name: name.to_string(),
        method: "POST".to_string(),
        url: "http://localhost:8080/users".to_string(),
        description: String::new(),
        order,
        query_params: Vec::new(),
        headers: BTreeMap::new(),
        body: RequestBody::default(),
    }
}

/// req-0001 · CA-003 — A collection holding the given requests.
fn collection(name: &str, requests: Vec<RequestDoc>) -> CollectionDoc {
    CollectionDoc {
        schema_version: SCHEMA_VERSION,
        id: "col_users".to_string(),
        name: name.to_string(),
        description: String::new(),
        requests,
    }
}

/// req-0001 · CA-003 · RN-008 — After a rename, a reorder, a disabled parameter
/// and a new body kind, the saved document shows all four changes while the
/// request identifier is unchanged.
#[test]
fn ca_003_document_reflects_edits_and_keeps_request_identity() {
    let original = request("req_create", "Create user (old)", 1);
    let original_id = original.id.clone();

    let mut edited = original;
    edited.name = "Create user".to_string();
    edited.order = 2;
    edited.query_params.push(QueryParam {
        key: "dry-run".to_string(),
        value: "true".to_string(),
        enabled: false,
    });
    edited.body = RequestBody {
        kind: BodyKind::Json,
        content: "{\"name\":\"Ada\"}".to_string(),
        fields: BTreeMap::new(),
    };

    let document = collection(
        "Users API",
        vec![edited, request("req_list", "List users", 1)],
    );
    let text = toml::to_string(&document).expect("the collection is serialisable");
    let value: toml::Value = toml::from_str(&text).expect("the document is TOML");

    assert_eq!(value["name"].as_str(), Some("Users API"));
    assert_eq!(
        value["schema_version"].as_integer(),
        Some(i64::from(SCHEMA_VERSION))
    );
    // Serialisation writes requests in ascending `order`, not vector order.
    assert_eq!(value["requests"][0]["id"].as_str(), Some("req_list"));
    assert_eq!(value["requests"][0]["order"].as_integer(), Some(1));
    assert_eq!(
        value["requests"][1]["id"].as_str(),
        Some(original_id.as_str())
    );
    assert_eq!(value["requests"][1]["order"].as_integer(), Some(2));
    assert_eq!(value["requests"][1]["name"].as_str(), Some("Create user"));
    assert_eq!(
        value["requests"][1]["query_params"][0]["enabled"],
        toml::Value::Boolean(false)
    );
    assert_eq!(value["requests"][1]["body"]["kind"].as_str(), Some("json"));

    let decoded: CollectionDoc = toml::from_str(&text).expect("the document round-trips");
    assert_eq!(decoded.requests[0].id, "req_list");
    assert_eq!(decoded.requests[1].id, original_id);
    assert!(!decoded.requests[1].query_params[0].enabled);
    assert_eq!(decoded.requests[1].body.kind, BodyKind::Json);
    // The file is the canonical, ascending-order representation (RN-008).
    let mut canonical = document;
    canonical.sort_requests();
    assert_eq!(decoded, canonical);
}

/// req-0001 · CA-003 · RN-011 — Each selectable body kind is reflected in the
/// document and survives a round-trip without changing the request identity.
#[test]
fn ca_003_rn_011_every_body_kind_round_trips_through_the_document() {
    for (kind, expected) in [
        (BodyKind::None, "none"),
        (BodyKind::Json, "json"),
        (BodyKind::Raw, "raw"),
        (BodyKind::Form, "form"),
    ] {
        let mut item = request("req_body", "Body", 1);
        item.body = RequestBody {
            kind,
            content: "payload".to_string(),
            fields: BTreeMap::new(),
        };
        let document = collection("Bodies", vec![item]);

        let text = toml::to_string(&document).expect("the collection is serialisable");
        let value: toml::Value = toml::from_str(&text).expect("the document is TOML");
        assert_eq!(
            value["requests"][0]["body"]["kind"].as_str(),
            Some(expected)
        );

        let decoded: CollectionDoc = toml::from_str(&text).expect("the document round-trips");
        assert_eq!(decoded.requests[0].id, "req_body");
        assert_eq!(decoded.requests[0].body.kind, kind);
        assert_eq!(decoded, document);
    }
}

static ROOT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// req-0001 · CA-011 — A private data root, unique per process and test.
struct DataRoot {
    path: PathBuf,
}

impl DataRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "rest-debug-collection-{}-{}",
            std::process::id(),
            ROOT_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("the temporary data root is created");
        Self { path }
    }
}

/// req-0001 · CA-011 — Every file below `directory` with its exact bytes.
fn files_under(directory: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                files.push((path.clone(), fs::read(&path).expect("the file is readable")));
            }
        }
    }
    files.sort();
    files
}

fn assert_no_temporary_files(root: &DataRoot) {
    assert!(
        files_under(&root.path)
            .iter()
            .all(|(path, _)| !path.to_string_lossy().ends_with(".tmp")),
        "no .tmp residue is allowed"
    );
}

/// req-0001 · CA-011 — Saving one collection rewrites exactly one file: a
/// sibling collection, a sibling environment and `workspace.toml` keep their
/// bytes and no temporary file survives the atomic rename.
#[test]
fn ca_011_saving_one_collection_rewrites_only_its_own_file_and_leaves_no_tmp() {
    let root = DataRoot::new();
    let target = collection_file_path(&root.path, "target");
    let sibling = collection_file_path(&root.path, "sibling");
    let environment = root.path.join("environments/dev.toml");
    let workspace = root.path.join("workspace.toml");
    for path in [&target, &sibling, &environment, &workspace] {
        write_atomic_file(path, "untouched = true\n").expect("the sibling is seeded");
    }
    let before = files_under(&root.path);
    assert_eq!(before.len(), 4);

    let mut document = collection("Target", vec![request("req_one", "One", 1)]);
    document.id = "col_target".to_owned();
    save_collection_doc(&target, &document).expect("the collection is saved");

    for (path, bytes) in before {
        if path == target {
            continue;
        }
        assert_eq!(
            fs::read(&path).expect("the sibling is still readable"),
            bytes,
            "{} changed",
            path.display()
        );
    }
    assert_ne!(
        fs::read(&target).expect("the target is readable"),
        b"untouched = true\n"
    );
    assert_no_temporary_files(&root);
}

/// req-0001 · CA-003 · RN-008 · RN-010 · RN-011 — The stored collection keeps
/// request identity, explicit order, a disabled query parameter and every
/// `BodyKind`; serialised requests are written in ascending order.
#[test]
fn ca_003_rn_008_rn_010_rn_011_a_stored_collection_round_trips_every_body_kind_and_disabled_parameter(
) {
    let root = DataRoot::new();
    let target = collection_file_path(&root.path, "bodies");

    let mut none = request("req_none", "None", 4);
    none.body = RequestBody::default();
    let mut json = request("req_json", "Json", 1);
    json.body = RequestBody {
        kind: BodyKind::Json,
        content: "{\"name\":\"Ada\"}".to_owned(),
        fields: BTreeMap::new(),
    };
    json.query_params.push(QueryParam {
        key: "dry-run".to_owned(),
        value: "true".to_owned(),
        enabled: false,
    });
    let mut raw = request("req_raw", "Raw", 3);
    raw.body = RequestBody {
        kind: BodyKind::Raw,
        content: "plain text".to_owned(),
        fields: BTreeMap::new(),
    };
    let mut form = request("req_form", "Form", 2);
    form.body = RequestBody {
        kind: BodyKind::Form,
        content: String::new(),
        fields: BTreeMap::from([("page".to_owned(), "1".to_owned())]),
    };
    let document = collection("Bodies", vec![none, json, raw, form]);

    save_collection_doc(&target, &document).expect("the collection is saved");
    let bytes = fs::read(&target).expect("the file exists");
    let stored: CollectionDoc =
        toml::from_str(std::str::from_utf8(&bytes).expect("the file is UTF-8"))
            .expect("the stored collection is parsed");
    let mut canonical = document.clone();
    canonical.sort_requests();
    assert_eq!(stored, canonical);
    assert_eq!(stored.id, "col_users");
    assert_eq!(stored.name, "Bodies");

    let value: toml::Value = toml::from_slice(&bytes).expect("the file is TOML");
    let ids: Vec<&str> = value["requests"]
        .as_array()
        .expect("requests is an array")
        .iter()
        .map(|item| item["id"].as_str().expect("the id is a string"))
        .collect();
    assert_eq!(ids, ["req_json", "req_form", "req_raw", "req_none"]);
    assert_eq!(value["requests"][0]["order"].as_integer(), Some(1));
    assert_eq!(
        value["requests"][0]["query_params"][0]["enabled"],
        toml::Value::Boolean(false)
    );
    assert_eq!(
        value["requests"][0]["query_params"][0]["key"].as_str(),
        Some("dry-run")
    );
    for (index, expected) in ["json", "form", "raw", "none"].iter().enumerate() {
        assert_eq!(
            value["requests"][index]["body"]["kind"].as_str(),
            Some(*expected)
        );
    }

    assert!(!stored.requests[0].query_params[0].enabled);
    assert_eq!(stored.requests[1].body.kind, BodyKind::Form);
    assert_eq!(stored.requests[1].body.fields["page"], "1");
    assert_eq!(stored.requests[2].body.content, "plain text");
    assert_eq!(stored.requests[3].body.kind, BodyKind::None);
    assert_no_temporary_files(&root);
}

/// req-0001 · RN-007 · CA-011 — An unsafe file stem is refused before the
/// atomic write starts: the file is absent and no byte changes anywhere.
#[test]
fn ca_011_rn_007_an_unsafe_collection_file_stem_is_refused_without_a_write() {
    let root = DataRoot::new();
    for candidate in ["bad name.toml", "..evil.toml"] {
        let target = root.path.join(candidate);
        let before = files_under(&root.path);

        let error = save_collection_doc(&target, &collection("Unsafe", Vec::new()))
            .expect_err("the unsafe stem is refused");

        assert!(matches!(error, SaveDocError::InvalidTargetPath { .. }));
        assert!(!target.exists(), "{candidate} must not be created");
        assert_eq!(files_under(&root.path), before, "nothing may be written");
        assert_no_temporary_files(&root);
    }
}

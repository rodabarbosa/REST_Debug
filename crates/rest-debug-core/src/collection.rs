//! req-0001 · RF-003 · RN-008 · RN-009 · RN-010 · RN-011 · CA-003 · CA-011 — Collection document.
//!
//! The collection owns its requests and their identifiers. A display-name
//! change or a reorder never changes an identifier and never renames the file
//! (RN-008, RN-009). Serialisation always writes requests in ascending `order`,
//! so an unchanged document produces identical bytes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use crate::error::SaveDocError;

/// The single payload kind of a request (RN-011).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind {
    /// No payload is sent.
    #[default]
    None,
    /// A JSON document, sent with the JSON content type.
    Json,
    /// An arbitrary text payload.
    Raw,
    /// Form fields, sent URL-encoded.
    Form,
}

/// The payload of a request: exactly one kind, with its content or fields (RN-011).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RequestBody {
    /// Selected payload kind.
    pub kind: BodyKind,
    /// Text of a `json` or `raw` payload.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content: String,
    /// Fields of a `form` payload, serialised in alphabetical order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

fn default_true() -> bool {
    true
}

/// One query parameter of a request (RN-010).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryParam {
    /// Name of the parameter.
    pub key: String,
    /// Value of the parameter, which may contain a placeholder (RN-013).
    pub value: String,
    /// Only enabled parameters reach the final address (RN-010).
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// One request of a collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestDoc {
    /// Stable identifier, prefixed with `req_`; unchanged by a rename (RN-008).
    pub id: String,
    /// Display name of the request.
    pub name: String,
    /// HTTP method of the request.
    pub method: String,
    /// Address of the request, which may contain placeholders (RN-013).
    pub url: String,
    /// Optional description of the request.
    #[serde(default)]
    pub description: String,
    /// Position of the request inside the collection (RN-008).
    pub order: u32,
    /// Query parameters, including the disabled ones (RN-010).
    #[serde(default)]
    pub query_params: Vec<QueryParam>,
    /// Headers, serialised in alphabetical order; values are sensitive.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Payload of the request.
    #[serde(default)]
    pub body: RequestBody,
}

/// The collection document and its requests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionDoc {
    /// Version marker of the document.
    #[serde(default = "crate::schema_version_default")]
    pub schema_version: u32,
    /// Stable identifier, prefixed with `col_`.
    pub id: String,
    /// Display name; changing it never renames the file (RN-009).
    pub name: String,
    /// Optional description of the collection.
    #[serde(default)]
    pub description: String,
    /// Requests, always written in ascending `order` (RN-008).
    #[serde(default, serialize_with = "serialize_requests_in_order")]
    pub requests: Vec<RequestDoc>,
}

impl CollectionDoc {
    /// Sorts the requests by their explicit order (RN-008).
    pub fn sort_requests(&mut self) {
        self.requests.sort_by_key(|request| request.order);
    }
}

fn serialize_requests_in_order<S>(requests: &[RequestDoc], serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let mut ordered = requests.to_vec();
    ordered.sort_by_key(|request| request.order);
    ordered.serialize(serializer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: &str, order: u32) -> RequestDoc {
        RequestDoc {
            id: id.to_string(),
            name: id.to_string(),
            method: "GET".to_string(),
            url: "http://localhost:8080/users".to_string(),
            description: String::new(),
            order,
            query_params: Vec::new(),
            headers: BTreeMap::new(),
            body: RequestBody::default(),
        }
    }

    fn collection(requests: Vec<RequestDoc>) -> CollectionDoc {
        CollectionDoc {
            schema_version: crate::SCHEMA_VERSION,
            id: "col_main".to_string(),
            name: "Main".to_string(),
            description: String::new(),
            requests,
        }
    }

    #[test]
    fn rn_008_request_keeps_its_identifier_across_a_rename_and_a_reorder() {
        let mut document = collection(vec![request("req_one", 1), request("req_two", 2)]);
        document.requests[0].name = "Users".to_string();
        document.requests.reverse();

        let text = toml::to_string(&document).expect("the collection is serialisable");
        let decoded: CollectionDoc =
            toml::from_str(&text).expect("the collection is deserialisable");

        assert_eq!(decoded.requests[0].id, "req_one");
        assert_eq!(decoded.requests[0].name, "Users");
        assert_eq!(decoded.requests[1].id, "req_two");
    }

    #[test]
    fn requests_are_serialized_in_ascending_order() {
        let document = collection(vec![request("req_second", 2), request("req_first", 1)]);
        let text = toml::to_string(&document).expect("the collection is serialisable");
        let value: toml::Value = toml::from_str(&text).expect("the document is TOML");

        assert_eq!(value["requests"][0]["id"].as_str(), Some("req_first"));
        assert_eq!(value["requests"][1]["id"].as_str(), Some("req_second"));

        let mut document = document;
        document.sort_requests();
        assert_eq!(document.requests[0].id, "req_first");
    }

    #[test]
    fn rn_010_disabled_query_parameter_is_kept_in_the_document() {
        let mut one = request("req_one", 1);
        one.query_params.push(QueryParam {
            key: "debug".to_string(),
            value: "1".to_string(),
            enabled: false,
        });
        let document = collection(vec![one]);

        let text = toml::to_string(&document).expect("the collection is serialisable");
        let decoded: CollectionDoc =
            toml::from_str(&text).expect("the collection is deserialisable");

        assert!(!decoded.requests[0].query_params[0].enabled);
        assert_eq!(decoded.requests[0].query_params[0].key, "debug");
    }

    #[test]
    fn rn_011_body_has_exactly_one_kind() {
        for (kind, expected) in [
            (BodyKind::None, "none"),
            (BodyKind::Json, "json"),
            (BodyKind::Raw, "raw"),
            (BodyKind::Form, "form"),
        ] {
            assert_eq!(
                serde_json::to_value(kind).expect("the kind is serialisable"),
                serde_json::Value::String(expected.to_string())
            );
        }

        assert_eq!(BodyKind::default(), BodyKind::None);
    }

    #[test]
    fn ca_003_collection_document_reflects_name_order_body_and_disabled_parameter() {
        let mut one = request("req_one", 2);
        one.name = "Create user".to_string();
        one.query_params.push(QueryParam {
            key: "dry-run".to_string(),
            value: "true".to_string(),
            enabled: false,
        });
        one.body = RequestBody {
            kind: BodyKind::Json,
            content: "{\"name\":\"Ada\"}".to_string(),
            fields: BTreeMap::new(),
        };
        let document = collection(vec![request("req_zero", 1), one]);

        let text = toml::to_string(&document).expect("the collection is serialisable");
        let value: toml::Value = toml::from_str(&text).expect("the document is TOML");

        assert_eq!(value["name"].as_str(), Some("Main"));
        assert_eq!(value["requests"][0]["order"].as_integer(), Some(1));
        assert_eq!(value["requests"][1]["name"].as_str(), Some("Create user"));
        assert_eq!(
            value["requests"][1]["query_params"][0]["enabled"],
            toml::Value::Boolean(false)
        );
        assert_eq!(value["requests"][1]["body"]["kind"].as_str(), Some("json"));
    }

    #[test]
    fn collection_document_round_trips_through_toml() {
        let document = collection(vec![request("req_one", 1)]);
        let text = toml::to_string(&document).expect("the collection is serialisable");
        let decoded: CollectionDoc =
            toml::from_str(&text).expect("the collection is deserialisable");

        assert_eq!(decoded, document);
    }

    #[test]
    fn an_unchanged_document_serializes_to_identical_bytes() {
        let document = collection(vec![request("req_two", 2), request("req_one", 1)]);
        let first = toml::to_string(&document).expect("the collection is serialisable");
        let second = toml::to_string(&document).expect("the collection is serialisable");

        assert_eq!(first, second);

        let decoded: CollectionDoc =
            toml::from_str(&first).expect("the collection is deserialisable");
        assert_eq!(
            toml::to_string(&decoded).expect("the collection is serialisable"),
            first
        );
    }
}

/// req-0001 · RF-009 · RN-009 · RN-011 · CA-011 — Stores a collection in one
/// TOML file, with requests ordered by `order`.
pub fn save_collection_doc(
    file_path: &std::path::Path,
    collection: &CollectionDoc,
) -> Result<(), SaveDocError> {
    use crate::storage::{is_safe_stem, write_atomic_file};

    let stem = file_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !is_safe_stem(stem) {
        return Err(SaveDocError::InvalidTargetPath {
            path: file_path.to_string_lossy().into_owned(),
        });
    }

    let mut ordered = collection.clone();
    ordered.sort_requests();
    let serialized = toml::to_string_pretty(&ordered)?;
    write_atomic_file(file_path, &serialized)
}

#[cfg(test)]
mod storage_tests {
    use super::*;
    use crate::storage::{collection_file_path, test_support::TempDir, write_atomic_file};
    use std::path::{Path, PathBuf};

    fn files_under(directory: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in std::fs::read_dir(directory).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(files_under(&path));
            } else {
                files.push(path);
            }
        }
        files.sort();
        files
    }

    fn document(id: &str) -> CollectionDoc {
        CollectionDoc {
            schema_version: crate::SCHEMA_VERSION,
            id: id.to_owned(),
            name: id.to_owned(),
            description: String::new(),
            requests: Vec::new(),
        }
    }

    fn request(id: &str, order: u32) -> RequestDoc {
        RequestDoc {
            id: id.to_owned(),
            name: id.to_owned(),
            method: "GET".to_owned(),
            url: "http://localhost".to_owned(),
            description: String::new(),
            order,
            query_params: Vec::new(),
            headers: BTreeMap::new(),
            body: RequestBody::default(),
        }
    }

    #[test]
    fn ca_011_saving_one_collection_rewrites_only_its_own_file() {
        let directory = TempDir::new();
        let root = &directory.path;
        let sibling = collection_file_path(root, "sibling");
        let target = collection_file_path(root, "target");
        let environment = root.join("environments/dev.toml");
        let workspace = root.join("workspace.toml");
        for path in [&sibling, &environment, &workspace] {
            write_atomic_file(path, "untouched = true\n").unwrap();
        }
        write_atomic_file(&target, "old = true\n").unwrap();
        let before: Vec<(PathBuf, Vec<u8>)> = files_under(root)
            .into_iter()
            .map(|path| (path.clone(), std::fs::read(&path).unwrap()))
            .collect();

        let mut collection = document("col_target");
        collection.requests.push(request("req_1", 1));
        save_collection_doc(&target, &collection).expect("the collection is saved");

        for (path, bytes) in before {
            if path == target {
                continue;
            }
            assert_eq!(
                std::fs::read(&path).unwrap(),
                bytes,
                "{} changed",
                path.display()
            );
        }
        assert!(std::fs::read(&target).unwrap() != b"old = true\n");
        assert!(files_under(root)
            .iter()
            .all(|path| !path.to_string_lossy().ends_with(".tmp")));
    }

    #[test]
    fn rn_011_stored_requests_are_sorted_by_order() {
        let directory = TempDir::new();
        let target = collection_file_path(&directory.path, "ordered");
        let mut collection = document("col_ordered");
        collection.requests.push(request("third", 3));
        collection.requests.push(request("first", 1));
        collection.requests.push(request("second", 2));

        save_collection_doc(&target, &collection).expect("the collection is saved");
        let stored: CollectionDoc =
            toml::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
        let ids: Vec<&str> = stored
            .requests
            .iter()
            .map(|request| request.id.as_str())
            .collect();
        assert_eq!(ids, ["first", "second", "third"]);
    }

    #[test]
    fn rn_011_an_unsafe_file_stem_is_refused() {
        let directory = TempDir::new();
        let target = directory.path.join("collections/bad name.toml");
        let error =
            save_collection_doc(&target, &document("col_unsafe")).expect_err("the path is refused");
        assert!(matches!(error, SaveDocError::InvalidTargetPath { .. }));
        assert!(!target.exists());
    }
}

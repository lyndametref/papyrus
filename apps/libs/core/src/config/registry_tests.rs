//! Completeness checks for the configuration listing key registry.

use indexmap::IndexMap;
use serde::Serialize;

use crate::model::{
    DecisionType, DocumentType, Field, FieldKind, RecordModel, Role, StatusPair, Verb,
};

use super::list::{DECISION_KEYS, DOCUMENT_KEYS, FIELD_KEYS};

fn full_field() -> Field {
    Field {
        key: "body".to_owned(),
        heading: Some("Body".to_owned()),
        option: Some("body".to_owned()),
        name: Some("Body".to_owned()),
        kind: FieldKind::Text,
        required: true,
        verbs: Some(vec![Verb::Create]),
        help: Some("help".to_owned()),
        values: Some(serde_yaml::Value::String("value".to_owned())),
        unknown: serde_yaml::Mapping::new(),
    }
}

fn full_role() -> Role {
    Role {
        fields: vec![full_field()],
        unknown: serde_yaml::Mapping::new(),
    }
}

fn full_document_type() -> DocumentType {
    DocumentType {
        model: RecordModel::Grouped,
        prefix: "WID".to_owned(),
        directory: "widgets/".to_owned(),
        record_name: Some("Widget".to_owned()),
        plural: Some("Widgets".to_owned()),
        summary: Some("A widget".to_owned()),
        statuses: Some(vec![StatusPair {
            name: "active".to_owned(),
            verb: "activate".to_owned(),
        }]),
        default_status: Some("active".to_owned()),
        slots: vec!["slot".to_owned()],
        fields: Some(vec![full_field()]),
        group: Some(full_role()),
        member: Some(full_role()),
        field_defaults: IndexMap::from([(
            "body".to_owned(),
            serde_yaml::Value::String("value".to_owned()),
        )]),
        unknown: serde_yaml::Mapping::new(),
    }
}

fn full_decision_type() -> DecisionType {
    DecisionType {
        prefix: "DEC".to_owned(),
        directory: "decisions/".to_owned(),
        unknown: serde_yaml::Mapping::new(),
    }
}

fn model_keys<T: Serialize>(value: &T) -> Vec<String> {
    let mapping = serde_yaml::to_value(value).expect("model serializes");
    mapping
        .as_mapping()
        .expect("model serializes to a mapping")
        .keys()
        .map(|key| key.as_str().expect("key is text").to_owned())
        .collect()
}

fn declared(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn should_declare_every_model_field_in_the_listing_registry() {
    assert_eq!(model_keys(&full_document_type()), declared(DOCUMENT_KEYS));
    assert_eq!(model_keys(&full_decision_type()), declared(DECISION_KEYS));
    assert_eq!(model_keys(&full_field()), declared(FIELD_KEYS));
}

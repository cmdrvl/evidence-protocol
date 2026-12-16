use evidence_protocol::v0::control::{Control, Handoff, HandoffSchema, JSON_SCHEMA, State};
use serde_json::{Value, from_str, from_value, json, to_value};

#[test]
fn control_and_handoff_round_trip_through_the_schema() {
    let schema: Value = from_str(JSON_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let valid: Value = from_str(include_str!("../fixtures/controls/brief.json")).unwrap();
    let control: Control = from_value(valid.clone()).unwrap();
    assert_eq!(valid, to_value(&control).unwrap());
    assert!(validator.is_valid(&valid));
    let handoff = Handoff {
        schema: HandoffSchema::V0,
        inputs: [("table.csv".into(), control.run_id.clone())].into(),
        control,
        previous: None,
    };
    let value = to_value(&handoff).unwrap();
    assert!(validator.is_valid(&value));
    assert_eq!(from_value::<Handoff>(value).unwrap(), handoff);
}

#[test]
fn unknown_effect_classes_are_rejected() {
    let schema: Value = from_str(JSON_SCHEMA).unwrap();
    let invalid: Value =
        from_str(include_str!("../fixtures/controls/invalid-effect.json")).unwrap();
    assert!(
        !jsonschema::validator_for(&schema)
            .unwrap()
            .is_valid(&invalid)
    );
    assert!(from_value::<Control>(invalid).is_err());
}

#[test]
fn partial_control_with_unknown_round_trips_and_schema_rejects_unknown_state() {
    let schema: Value = from_str(JSON_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let valid: Value = from_str(include_str!("../fixtures/controls/partial-brief.json")).unwrap();
    let control: Control = from_value(valid.clone()).unwrap();
    assert_eq!(control.state, State::Partial);
    assert!(!control.unknowns.is_empty());
    assert_eq!(valid, to_value(&control).unwrap());
    assert!(validator.is_valid(&valid));

    let handoff = Handoff {
        schema: HandoffSchema::V0,
        inputs: [("partial-control".into(), control.run_id.clone())].into(),
        control,
        previous: None,
    };
    let handoff_value = to_value(&handoff).unwrap();
    assert!(validator.is_valid(&handoff_value));
    assert_eq!(from_value::<Handoff>(handoff_value).unwrap(), handoff);

    let mut invalid = valid;
    let replaced_state = invalid
        .as_object_mut()
        .and_then(|object| object.insert("state".to_owned(), json!("future_state")));
    assert!(replaced_state.is_some());
    assert!(!validator.is_valid(&invalid));
    assert!(from_value::<Control>(invalid).is_err());
}

#[test]
fn existing_control_state_wire_values_remain_unchanged() {
    assert_eq!(to_value(State::Clean).unwrap(), json!("clean"));
    assert_eq!(to_value(State::Negative).unwrap(), json!("negative"));
    assert_eq!(to_value(State::Refused).unwrap(), json!("refused"));
    assert_eq!(to_value(State::Partial).unwrap(), json!("partial"));
}

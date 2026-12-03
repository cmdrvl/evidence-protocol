use evidence_protocol::v0::control::{Control, Handoff, HandoffSchema, JSON_SCHEMA};
use serde_json::{Value, from_str, from_value, to_value};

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

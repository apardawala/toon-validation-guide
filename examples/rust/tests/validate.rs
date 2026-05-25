use std::{fs, path::PathBuf};

use jsonschema::Validator;
use serde_json::{json, Value};
use toon_format::{decode_default, encode_default};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read_toon(name: &str) -> Value {
    let path = fixtures_dir().join("toon").join(name);
    let src = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
    decode_default(&src).unwrap_or_else(|e| panic!("decode {}: {}", path.display(), e))
}

fn read_schema(name: &str) -> Value {
    let path = fixtures_dir().join("schemas").join(name);
    let src = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {}", path.display(), e));
    serde_json::from_str(&src).unwrap_or_else(|e| panic!("parse {}: {}", path.display(), e))
}

fn validator_for(schema: &Value) -> Validator {
    jsonschema::draft202012::new(schema).expect("compile schema as Draft 2020-12")
}

#[test]
fn primitive_object_validates() {
    let instance = read_toon("user.toon");
    let schema = read_schema("user.schema.json");
    let validator = validator_for(&schema);
    assert!(validator.is_valid(&instance), "user.toon should validate against user.schema.json");
}

#[test]
fn primitive_object_rejects_missing_required() {
    let schema = read_schema("user.schema.json");
    let validator = validator_for(&schema);
    let bad = json!({ "name": "Ada" });
    assert!(!validator.is_valid(&bad), "missing 'active' should fail required");
}

#[test]
fn tabular_array_validates() {
    let instance = read_toon("users-tabular.toon");
    let schema = read_schema("users-tabular.schema.json");
    let validator = validator_for(&schema);
    assert!(
        validator.is_valid(&instance),
        "users-tabular.toon should validate; instance = {instance}"
    );
}

#[test]
fn tabular_array_rejects_unknown_role() {
    let schema = read_schema("users-tabular.schema.json");
    let validator = validator_for(&schema);
    let bad = json!({ "users": [{ "id": 1, "name": "X", "role": "wizard" }] });
    assert!(!validator.is_valid(&bad), "role 'wizard' not in enum");
}

#[test]
fn nested_optional_validates() {
    let instance = read_toon("nested-optional.toon");
    let schema = read_schema("nested-optional.schema.json");
    let validator = validator_for(&schema);
    assert!(
        validator.is_valid(&instance),
        "nested-optional.toon should validate; instance = {instance}"
    );
}

#[test]
fn nested_optional_rejects_invalid_enum() {
    let schema = read_schema("nested-optional.schema.json");
    let validator = validator_for(&schema);
    let bad = json!({ "profile": { "name": "Ada", "status": "banished" } });
    assert!(!validator.is_valid(&bad), "status 'banished' not in enum");
}

// Integer vs number empirical matrix.
//
// TOON has one numeric type. JSON Schema has two. This test records what each
// candidate schema variant does in the Rust ecosystem (jsonschema crate against
// values decoded via toon-format). The §5 recommendation in GUIDE.md is
// grounded in what this matrix actually shows.
#[test]
fn matrix_integer_vs_number() {
    let instance = read_toon("integer-vs-number.toon");
    let count = &instance["count"];
    let ratio = &instance["ratio"];

    let as_integer = json!({ "type": "integer" });
    let as_number_mult1 = json!({ "type": "number", "multipleOf": 1 });
    let as_integer_or_number = json!({ "type": ["integer", "number"] });
    let as_number = json!({ "type": "number" });

    let v_int = validator_for(&as_integer);
    let v_mult1 = validator_for(&as_number_mult1);
    let v_union = validator_for(&as_integer_or_number);
    let v_num = validator_for(&as_number);

    let count_int = v_int.is_valid(count);
    let count_mult1 = v_mult1.is_valid(count);
    let count_union = v_union.is_valid(count);
    let count_num = v_num.is_valid(count);

    let ratio_int = v_int.is_valid(ratio);
    let ratio_mult1 = v_mult1.is_valid(ratio);
    let ratio_union = v_union.is_valid(ratio);
    let ratio_num = v_num.is_valid(ratio);

    println!("\n=== Rust jsonschema matrix ===");
    println!("count = {count} (TOON: '42')");
    println!("  type:integer            -> {count_int}");
    println!("  type:number+multipleOf1 -> {count_mult1}");
    println!("  type:[integer,number]   -> {count_union}");
    println!("  type:number             -> {count_num}");
    println!("ratio = {ratio} (TOON: '3.14')");
    println!("  type:integer            -> {ratio_int}");
    println!("  type:number+multipleOf1 -> {ratio_mult1}");
    println!("  type:[integer,number]   -> {ratio_union}");
    println!("  type:number             -> {ratio_num}");
    println!();

    // Assertions the guide should be able to make. If any flip, the
    // §5 recommendation in GUIDE.md needs re-examination.
    assert!(count_int, "Rust serde_json preserves int-ness: 42 should satisfy type:integer");
    assert!(count_mult1, "42 should satisfy type:number + multipleOf:1");
    assert!(count_union, "42 should satisfy type:[integer,number]");
    assert!(count_num, "42 should satisfy type:number");

    assert!(!ratio_int, "3.14 should NOT satisfy type:integer");
    assert!(!ratio_mult1, "3.14 should NOT satisfy type:number + multipleOf:1 (footgun)");
    assert!(ratio_union, "3.14 satisfies type:[integer,number] -- the footgun the guide warns about");
    assert!(ratio_num, "3.14 should satisfy type:number");
}

// JSON Schema round-trip through TOON.
//
// The guide's §8 claims that JSON Schema documents survive encode → decode
// with no loss. This test pins that claim: each example schema is encoded as
// TOON, decoded back, and compared against the original.
#[test]
fn json_schema_documents_round_trip() {
    let names = [
        "user.schema.json",
        "users-tabular.schema.json",
        "integer-vs-number.schema.json",
        "nested-optional.schema.json",
    ];

    for name in names {
        let original = read_schema(name);
        let toon = encode_default(&original)
            .unwrap_or_else(|e| panic!("encode {name}: {e}"));
        let round_tripped: Value = decode_default(&toon)
            .unwrap_or_else(|e| panic!("decode {name}: {e}\n--- TOON ---\n{toon}"));
        assert_eq!(
            round_tripped, original,
            "schema {name} did not round-trip through TOON.\n--- TOON ---\n{toon}"
        );
    }
}

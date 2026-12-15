use sas_parser::value_expr::evaluate_text;
use std::collections::BTreeMap;

#[test]
fn shared_value_expression_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "fixtures/value_expr_vectors.json"
    ))
    .unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let expr = case["expr"].as_str().unwrap();
        let mut context = BTreeMap::new();
        if let Some(map) = case["context"].as_object() {
            for (key, value) in map {
                context.insert(key.clone(), value.as_f64().unwrap());
            }
        }
        let result = evaluate_text(expr, &context);
        if let Some(expected_error) = case.get("error_contains").and_then(|v| v.as_str()) {
            let error = result.expect_err(expr);
            assert!(error.contains(expected_error), "{expr}: {:?}", error);
        } else {
            let value = result.unwrap_or_else(|e| panic!("{expr}: {e}"));
            let expected = case["expected"].as_f64().unwrap();
            assert!((value - expected).abs() < 1e-9, "{expr}: got {value}, expected {expected}");
        }
    }
}

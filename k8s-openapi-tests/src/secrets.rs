//! Tests of the types that hold secrets.

use k8s_openapi::{
    api::{
        authentication::v1::{TokenRequestStatus, TokenReviewSpec},
        core::v1::Secret,
    },
    apimachinery::pkg::apis::meta::v1::ObjectMeta,
    serde_json,
};

fn round_trip<T>(input: &str) -> serde_json::Value where T: serde::de::DeserializeOwned + serde::Serialize {
    let value: T = serde_json::from_str(input).unwrap_or_else(|err| panic!("couldn't deserialize {input}: {err}"));
    serde_json::to_value(value).unwrap_or_else(|err| panic!("couldn't serialize the value deserialized from {input}: {err}"))
}

#[test]
fn deserialize_all_fields() {
    fn check<T>(expected: &serde_json::Value) where T: serde::de::DeserializeOwned + serde::Serialize {
        assert_eq!(round_trip::<T>(&expected.to_string()), *expected, "the value changed after deserialization from a string and serialization");

        let value: T = serde_json::from_value(expected.clone()).unwrap_or_else(|err| panic!("couldn't deserialize the Value {expected}: {err}"));
        let actual = serde_json::to_value(value).unwrap_or_else(|err| panic!("couldn't serialize the value deserialized from {expected}: {err}"));
        assert_eq!(actual, *expected, "the value changed after deserialization from a Value and serialization");
    }

    check::<Secret>(&serde_json::json!({
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "name": "credentials", "annotations": { "note": "annotation" } },
        "data": { "login": "bG9naW4=", "password": "cGFzc3dvcmQ=" },
        "stringData": { "first": "one", "second": "two" },
        "immutable": true,
        "type": "Opaque",
    }));

    check::<TokenRequestStatus>(&serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z", "token": "token" }));

    check::<TokenReviewSpec>(&serde_json::json!({ "audiences": ["audience"], "token": "token" }));

    check::<ObjectMeta>(&serde_json::json!({
        "annotations": { "first": "one", "second": "two" },
        "creationTimestamp": "2026-01-01T00:00:00Z",
        "deletionGracePeriodSeconds": 30,
        "deletionTimestamp": "2026-01-02T00:00:00Z",
        "finalizers": ["finalizer"],
        "generateName": "credentials-",
        "generation": 1,
        "labels": { "app": "test" },
        "managedFields": [{
            "apiVersion": "v1",
            "fieldsType": "FieldsV1",
            "fieldsV1": { "f:data": {} },
            "manager": "manager",
            "operation": "Apply",
            "subresource": "status",
            "time": "2026-01-01T00:00:00Z",
        }],
        "name": "credentials",
        "namespace": "default",
        "ownerReferences": [{
            "apiVersion": "v1",
            "blockOwnerDeletion": true,
            "controller": true,
            "kind": "Pod",
            "name": "owner",
            "uid": "owner-uid",
        }],
        "resourceVersion": "1",
        "selfLink": "/api/v1/namespaces/default/secrets/credentials",
        "uid": "uid",
    }));
}

#[test]
fn deserialize_missing_and_null_secrets() {
    for input in [
        r#"{"apiVersion":"v1","kind":"Secret"}"#,
        r#"{"apiVersion":"v1","kind":"Secret","metadata":null,"data":null,"stringData":null}"#,
    ] {
        let expected = serde_json::json!({ "apiVersion": "v1", "kind": "Secret", "metadata": {} });
        assert_eq!(round_trip::<Secret>(input), expected, "Secret deserialized from {input} should have no secrets");
    }

    let expected = serde_json::json!({ "apiVersion": "v1", "kind": "Secret", "metadata": {}, "data": { "empty": "" } });
    let actual = round_trip::<Secret>(r#"{"apiVersion":"v1","kind":"Secret","data":{"empty":null}}"#);
    assert_eq!(actual, expected, "the null value in the data of Secret should be deserialized as empty");

    for input in ["{}", r#"{"annotations":null}"#] {
        assert_eq!(round_trip::<ObjectMeta>(input), serde_json::json!({}), "ObjectMeta deserialized from {input} should have no annotations");
    }

    let is_request_token_required = cfg!(any(feature = "test_v1_34", feature = "test_v1_35"));

    for input in [
        r#"{"expirationTimestamp":"2026-01-01T00:00:00Z"}"#,
        r#"{"expirationTimestamp":"2026-01-01T00:00:00Z","token":null}"#,
    ] {
        let expected =
            if is_request_token_required {
                serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z", "token": "" })
            }
            else {
                serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z" })
            };
        assert_eq!(round_trip::<TokenRequestStatus>(input), expected, "TokenRequestStatus deserialized from {input} should have no token");
    }

    for input in ["{}", r#"{"token":null}"#] {
        let expected = if is_request_token_required { serde_json::json!({}) } else { serde_json::json!({ "token": "" }) };
        assert_eq!(round_trip::<TokenReviewSpec>(input), expected, "TokenReviewSpec deserialized from {input} should have no token");
    }
}

#[test]
fn deserialize_duplicates_to_last_value() {
    let actual = round_trip::<Secret>(r#"{
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "annotations": { "note": "old" } },
        "metadata": { "annotations": { "note": "old", "note": "new" } },
        "data": { "dropped": "b2xk" },
        "data": { "key": "b2xk", "key": "bmV3" },
        "stringData": { "dropped": "old" },
        "stringData": { "key": "old", "key": "new" }
    }"#);
    let expected = serde_json::json!({
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "annotations": { "note": "new" } },
        "data": { "key": "bmV3" },
        "stringData": { "key": "new" },
    });
    assert_eq!(actual, expected, "the last of the duplicate values of Secret should be used");

    let actual = round_trip::<TokenRequestStatus>(r#"{"expirationTimestamp":"2026-01-01T00:00:00Z","token":"old","token":"new"}"#);
    let expected = serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z", "token": "new" });
    assert_eq!(actual, expected, "the last of the duplicate tokens of TokenRequestStatus should be used");

    let actual = round_trip::<TokenReviewSpec>(r#"{"token":"old","token":"new"}"#);
    assert_eq!(actual, serde_json::json!({ "token": "new" }), "the last of the duplicate tokens of TokenReviewSpec should be used");
}

#[test]
fn deserialize_invalid_after_secret() {
    fn check<T>(input: &str) where T: serde::de::DeserializeOwned {
        assert!(serde_json::from_str::<T>(input).is_err(), "deserialized an invalid value from {input}");
    }

    check::<Secret>(r#"{"apiVersion":"v1","kind":"Secret","data":{"key":"b2xk"},"immutable":"invalid"}"#);
    check::<Secret>(r#"{"apiVersion":"v1","stringData":{"key":"secret"},"kind":"ConfigMap"}"#);
    check::<Secret>(r#"{"apiVersion":"v1","kind":"Secret","data":{"first":"b2xk","second":1}}"#);
    check::<Secret>(r#"{"apiVersion":"v1","kind":"Secret","stringData":{"first":"secret","second":1}}"#);
    check::<TokenRequestStatus>(r#"{"token":"secret","expirationTimestamp":1}"#);
    check::<TokenReviewSpec>(r#"{"token":"secret","audiences":1}"#);
    check::<ObjectMeta>(r#"{"annotations":{"key":"secret"},"generation":"invalid"}"#);
}

#[test]
fn deserialize_truncated() {
    fn check<T>(input: &str) where T: serde::de::DeserializeOwned {
        for len in 0..input.len() {
            let input = &input[..len];
            let is_eof = serde_json::from_str::<T>(input).is_err_and(|err| err.is_eof());
            assert!(is_eof, "deserialization of the truncated input {input:?} should fail with the EOF error");
        }
    }

    check::<Secret>(
        r#"{"apiVersion":"v1","kind":"Secret","metadata":{"annotations":{"note":"secret"}},"data":{"key":"b2xk"},"stringData":{"key":"secret"},"type":"Opaque"}"#);
    check::<TokenRequestStatus>(r#"{"token":"secret","expirationTimestamp":"2026-01-01T00:00:00Z"}"#);
    check::<TokenReviewSpec>(r#"{"token":"secret","audiences":["audience"]}"#);
    check::<ObjectMeta>(r#"{"annotations":{"key":"secret"},"name":"credentials"}"#);
}

#[cfg(any(feature = "test_v1_34", feature = "test_v1_35"))]
#[test]
fn deserialize_token_request_status_without_expiration_timestamp() {
    let err = serde_json::from_str::<TokenRequestStatus>(r#"{"token":"secret"}"#).expect_err("deserialized TokenRequestStatus without expirationTimestamp");
    assert!(err.to_string().contains("missing field `expirationTimestamp`"), "unexpected error for the missing expirationTimestamp: {err}");
}

#[test]
fn secret_clone_outlives_original() {
    let expected = serde_json::json!({
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "name": "credentials", "annotations": { "note": "annotation" } },
        "data": { "password": "cGFzc3dvcmQ=" },
        "stringData": { "token": "token" },
        "immutable": true,
        "type": "Opaque",
    });
    let original: Secret = serde_json::from_value(expected.clone()).expect("couldn't deserialize Secret");

    let copy = original.clone();
    drop(original);

    let actual = serde_json::to_value(copy).expect("couldn't serialize Secret");
    assert_eq!(actual, expected, "the clone of Secret has been changed by dropping its original");
}

#[cfg(feature = "zeroize")]
#[test]
fn object_meta_zeroizes_only_annotations() {
    use zeroize::Zeroize;

    let mut meta: ObjectMeta =
        serde_json::from_value(serde_json::json!({
            "name": "credentials",
            "namespace": "default",
            "labels": { "app": "test" },
            "finalizers": ["finalizer"],
            "annotations": { "first": "secret", "second": "secret" },
        }))
        .expect("couldn't deserialize ObjectMeta");

    meta.zeroize();

    let actual = serde_json::to_value(meta).expect("couldn't serialize ObjectMeta");
    let expected = serde_json::json!({
        "name": "credentials",
        "namespace": "default",
        "labels": { "app": "test" },
        "finalizers": ["finalizer"],
        "annotations": { "first": "", "second": "" },
    });
    assert_eq!(actual, expected, "only annotation values of ObjectMeta should be zeroized");
}

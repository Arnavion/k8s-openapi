//! Tests of the types that hold secrets.

use k8s_openapi::{api::core::v1::Secret, serde_json};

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
    use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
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

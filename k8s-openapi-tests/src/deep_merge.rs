use std::collections::BTreeMap;

use k8s_openapi::{
    api::{
        apps::v1::StatefulSetSpec,
        authentication::v1::{TokenRequestStatus, TokenReviewSpec},
        core::v1::{PersistentVolumeClaim, PersistentVolumeClaimSpec, Secret, VolumeResourceRequirements},
    },
    apimachinery::pkg::{api::resource::Quantity, apis::meta::v1::ObjectMeta},
    serde_json,
    DeepMerge,
};

fn merge<T>(current: serde_json::Value, new: serde_json::Value) -> serde_json::Value
where
    T: DeepMerge + serde::de::DeserializeOwned + serde::Serialize,
{
    let mut current: T = serde_json::from_value(current).expect("couldn't deserialize the current value");
    let new = serde_json::from_value(new).expect("couldn't deserialize the new value");
    current.merge_from(new);
    serde_json::to_value(current).expect("couldn't serialize the merged value")
}

#[test]
fn stateful_set_volume_claim_templates_merge_by_name() {
    fn make_pvc(name: &str, storage_class: Option<&str>, storage: &str) -> PersistentVolumeClaim {
        PersistentVolumeClaim {
            metadata: ObjectMeta {
                name: Some(name.to_owned()),
                ..Default::default()
            },
            spec: Some(PersistentVolumeClaimSpec {
                storage_class_name: storage_class.map(ToOwned::to_owned),
                resources: Some(VolumeResourceRequirements {
                    requests: Some(BTreeMap::from([(
                        "storage".to_owned(),
                        Quantity(storage.to_owned()),
                    )])),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    let mut base = StatefulSetSpec {
        volume_claim_templates: Some(vec![
            make_pvc("data", Some("fast"), "10Gi"),
            make_pvc("logs", Some("slow"), "1Gi"),
        ]),
        ..Default::default()
    };

    // Let's assume the data PVC needs more storage space
    let patch = StatefulSetSpec {
        volume_claim_templates: Some(vec![make_pvc("data", None, "1024Gi")]),
        ..Default::default()
    };

    base.merge_from(patch);

    let pvcs =
        base
        .volume_claim_templates
        .expect("volume_claim_templates should be present");

    assert_eq!(pvcs.len(), 2, "both PVCs should be present after map merge");

    let data_pvc =
        pvcs
        .iter()
        .find(|p| p.metadata.name.as_deref() == Some("data"))
        .expect("data PVC should be present");
    assert_eq!(
        data_pvc
            .spec
            .as_ref()
            .and_then(|s| s.storage_class_name.as_deref()),
        Some("fast"),
        "data PVC storage class should be untouched",
    );
    assert_eq!(
        data_pvc
            .spec
            .as_ref()
            .and_then(|s| s.resources.as_ref())
            .and_then(|r| r.requests.as_ref())
            .and_then(|r| r.get("storage"))
            .map(|q| q.0.as_str()),
        Some("1024Gi"),
        "data PVC storage request should be updated",
    );

    let logs_pvc =
        pvcs
        .iter()
        .find(|p| p.metadata.name.as_deref() == Some("logs"))
        .expect("logs PVC should be retained after map merge");
    assert_eq!(
        logs_pvc,
        &make_pvc("logs", Some("slow"), "1Gi"),
        "logs PVC should be untouched",
    );
}

#[test]
fn secret_values_merge_by_key() {
    let actual = merge::<Secret>(
        serde_json::json!({
            "apiVersion": "v1",
            "kind": "Secret",
            "metadata": { "name": "credentials" },
            "data": { "replaced": "b2xk", "kept": "a2VlcA==" },
            "stringData": { "replaced": "old", "kept": "keep" },
            "type": "Opaque",
        }),
        serde_json::json!({
            "apiVersion": "v1",
            "kind": "Secret",
            "metadata": { "namespace": "default" },
            "data": { "replaced": "bmV3", "added": "YWRk" },
            "stringData": { "replaced": "new", "added": "add" },
            "immutable": true,
        }),
    );

    let expected = serde_json::json!({
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "name": "credentials", "namespace": "default" },
        "data": { "replaced": "bmV3", "kept": "a2VlcA==", "added": "YWRk" },
        "stringData": { "replaced": "new", "kept": "keep", "added": "add" },
        "immutable": true,
        "type": "Opaque",
    });
    assert_eq!(actual, expected, "Secret values should be merged by key, and the other fields should be merged too");
}

#[test]
fn token_request_status_is_replaced() {
    let new = serde_json::json!({ "expirationTimestamp": "2026-01-02T00:00:00Z", "token": "new" });
    let actual = merge::<TokenRequestStatus>(
        serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z", "token": "old" }),
        new.clone(),
    );
    assert_eq!(actual, new, "all fields of TokenRequestStatus should be replaced");
}

#[test]
fn token_review_spec_is_replaced() {
    let new = serde_json::json!({ "audiences": ["new"], "token": "new" });
    let actual = merge::<TokenReviewSpec>(
        serde_json::json!({ "audiences": ["old"], "token": "old" }),
        new.clone(),
    );
    assert_eq!(actual, new, "all fields of TokenReviewSpec should be replaced");
}

#[cfg(any(feature = "test_v1_34", feature = "test_v1_35"))]
#[test]
fn missing_token_keeps_current_token() {
    let actual = merge::<TokenReviewSpec>(
        serde_json::json!({ "audiences": ["old"], "token": "current" }),
        serde_json::json!({ "audiences": ["new"] }),
    );
    let expected = serde_json::json!({ "audiences": ["new"], "token": "current" });
    assert_eq!(actual, expected, "the current token of TokenReviewSpec should be kept");
}

#[cfg(any(feature = "test_v1_36", feature = "test_v1_37", feature = "test_v1_38"))]
#[test]
fn missing_token_keeps_current_token() {
    let actual = merge::<TokenRequestStatus>(
        serde_json::json!({ "expirationTimestamp": "2026-01-01T00:00:00Z", "token": "current" }),
        serde_json::json!({ "expirationTimestamp": "2026-01-02T00:00:00Z" }),
    );
    let expected = serde_json::json!({ "expirationTimestamp": "2026-01-02T00:00:00Z", "token": "current" });
    assert_eq!(actual, expected, "the current token of TokenRequestStatus should be kept");
}

#[test]
fn object_meta_annotations_merge_by_key() {
    let actual = merge::<ObjectMeta>(
        serde_json::json!({ "annotations": { "replaced": "old", "kept": "keep" } }),
        serde_json::json!({ "annotations": { "replaced": "new", "added": "add" } }),
    );
    let expected = serde_json::json!({ "annotations": { "replaced": "new", "kept": "keep", "added": "add" } });
    assert_eq!(actual, expected, "ObjectMeta annotations should be merged by key");
}

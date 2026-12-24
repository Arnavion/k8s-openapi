use futures_util::StreamExt;

#[tokio::test]
async fn watch_pods() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    let mut client = crate::Client::new("watch_event-watch_pods");

    let (request, response_body) = crate::clientset::watch_namespaced::<api::Pod>("kube-system", Default::default());
    let pod_watch_events = std::pin::pin!(client.get_multiple_values(request, response_body));

    let apiserver_pod =
        pod_watch_events
        .filter_map(|pod_watch_event| {
            let pod = match pod_watch_event {
                (crate::clientset::WatchResponse::Ok(meta::WatchEvent::Added(pod)), _) => pod,
                (crate::clientset::WatchResponse::Ok(_), _) => return std::future::ready(None),
                (other, status_code) => panic!("{other:?} {status_code}"),
            };

            let name = pod.metadata.name.as_deref();
            if name.is_some_and(|name| name.starts_with("kube-apiserver-")) {
                std::future::ready(Some(pod))
            }
            else {
                std::future::ready(None)
            }
        })
        .next().await
        .expect("couldn't find apiserver pod");

    let apiserver_container_spec =
        apiserver_pod
        .spec.expect("couldn't get apiserver pod spec")
        .containers
        .into_iter()
        .next().expect("couldn't get apiserver container spec");
    assert_eq!(apiserver_container_spec.name, "kube-apiserver");

    let apiserver_pod_status = apiserver_pod.status.expect("couldn't get apiserver pod status");
    assert_eq!(apiserver_pod_status.phase, Some("Running".to_string()));
}

#[tokio::test]
async fn watch_pods_without_initial_events() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    let mut client = crate::Client::new("watch_event-watch_pods_without_initial_events");

    let (request, response_body) = crate::clientset::watch_namespaced::<api::Pod>("kube-system", crate::clientset::WatchOptional {
        allow_watch_bookmarks: Some(true),
        resource_version: Some("0"),
        resource_version_match: Some("NotOlderThan"),
        send_initial_events: Some(true),
    });
    let pod_watch_events = std::pin::pin!(client.get_multiple_values(request, response_body));

    let initial_events_end_annotation =
        pod_watch_events
        .filter_map(|pod_watch_event| {
            let initial_events_end_annotation = match pod_watch_event {
                (crate::clientset::WatchResponse::Ok(meta::WatchEvent::Bookmark { mut annotations, resource_version: _ }), _) => annotations.remove("k8s.io/initial-events-end"),
                (crate::clientset::WatchResponse::Ok(_), _) => return std::future::ready(None),
                (other, status_code) => panic!("{other:?} {status_code}"),
            };

            std::future::ready(initial_events_end_annotation)
        })
        .next().await
        .expect("couldn't find initial events end annotation");

    assert_eq!(initial_events_end_annotation, "true");
}

#[test]
fn bookmark_events() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    let success_test_cases: &[(&[u8], _)] = &[
        // Minimal number of required fields
        (br#"{
            "type": "BOOKMARK",
            "object": {
                "metadata": {
                    "resourceVersion": "123"
                }
            }
        }"#, meta::WatchEvent::Bookmark {
            annotations: Default::default(),
            resource_version: "123".to_owned(),
        }),

        // Optionally contains annotations
        (br#"{
            "type": "BOOKMARK",
            "object": {
                "metadata": {
                    "annotations": {
                        "foo": "bar"
                    },
                    "resourceVersion": "123"
                }
            }
        }"#, meta::WatchEvent::Bookmark {
            annotations: [("foo".to_owned(), "bar".to_owned())].into_iter().collect(),
            resource_version: "123".to_owned(),
        }),

        // Extra fields that should be ignored
        (br#"{
            "type": "BOOKMARK",
            "object": {
                "apiVersion": "v1",
                "kind": "Pod",
                "metadata": {
                    "resourceVersion": "123",
                    "creationTimestamp": null
                },
                "spec": {
                    "containers": null
                },
                "status": {}
            }
        }"#, meta::WatchEvent::Bookmark {
            annotations: Default::default(),
            resource_version: "123".to_owned(),
        }),
    ];

    let failure_test_cases: &[&[u8]] = &[
        // Missing metadata
        br#"{
            "type": "BOOKMARK",
            "object": {
            }
        }"#,

        // Missing metadata.resourceVersion
        br#"{
            "type": "BOOKMARK",
            "object": {
                "metadata": {}
            }
        }"#,
    ];

    for (input, expected) in success_test_cases {
        let watch_response =
            crate::clientset::Response::try_from_parts(reqwest::StatusCode::OK, input)
            .expect("expected hard-coded test case to be deserialized successfully but it failed to deserialize");
        let watch_event = match watch_response {
            (crate::clientset::WatchResponse::<api::Pod>::Ok(watch_event), read) if read == input.len() => watch_event,
            watch_response => panic!("hard-coded test case did not deserialize as expected: {watch_response:?}"),
        };
        assert_eq!(watch_event, *expected);
    }

    for input in failure_test_cases {
        let err =
            <crate::clientset::WatchResponse::<api::Pod> as crate::clientset::Response>::try_from_parts(reqwest::StatusCode::OK, input)
            .expect_err("expected hard-coded failure test case to fail to deserialize but it deserialized successfully");
        match err {
            crate::clientset::ResponseError::Json(_) => (),
            crate::clientset::ResponseError::NeedMoreData => panic!("hard-coded test case did not fail to deserialize as expected: {err:?}"),
        }
    }
}

fn deserialize_same_as_object<T>(object: &str) where T: std::fmt::Debug + PartialEq + serde::de::DeserializeOwned {
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    fn deserialize<T>(input: &str) -> T where T: serde::de::DeserializeOwned {
        serde_json::from_str(input).unwrap_or_else(|err| panic!("couldn't deserialize {input}: {err}"))
    }

    for (r#type, expected) in [
        ("ADDED", meta::WatchEvent::<T>::Added(deserialize(object))),
        ("DELETED", meta::WatchEvent::Deleted(deserialize(object))),
        ("MODIFIED", meta::WatchEvent::Modified(deserialize(object))),
    ] {
        for input in [
            format!(r#"{{"type":"{type}","object":{object}}}"#),
            format!(r#"{{"object":{object},"type":"{type}"}}"#),
        ] {
            let actual: meta::WatchEvent<T> = deserialize(&input);
            assert_eq!(actual, expected, "the object of the watch event {input} differs from the same object deserialized directly");
        }
    }
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize)]
enum CustomEnum {
    Unit,
    Newtype(i32),
    Tuple(i32, String),
    Struct { value: i32 },
}

#[test]
fn deserialize_resource() {
    use k8s_openapi::api::core::v1 as api;

    deserialize_same_as_object::<api::Pod>(r#"{
        "apiVersion": "v1",
        "kind": "Pod",
        "metadata": { "name": "pod", "annotations": { "note": "annotation" }, "creationTimestamp": "2026-01-01T00:00:00Z", "generation": 1 },
        "spec": {
            "containers": [{
                "name": "container",
                "args": ["first", "second"],
                "livenessProbe": { "httpGet": { "path": "/", "port": 80 } },
                "readinessProbe": { "httpGet": { "path": "/", "port": "http" } },
                "resources": { "limits": { "cpu": "1", "memory": "1Gi" } },
                "securityContext": { "privileged": false }
            }],
            "nodeSelector": null,
            "terminationGracePeriodSeconds": 30
        },
        "status": { "phase": "Running", "unknown": { "nested": [1, null] } }
    }"#);

    deserialize_same_as_object::<api::Secret>(r#"{
        "apiVersion": "v1",
        "kind": "Secret",
        "metadata": { "name": "credentials", "annotations": { "note": "old", "note": "annotation" } },
        "data": { "empty": null, "password": "b2xk", "password": "cGFzc3dvcmQ=" },
        "stringData": { "token": "token" },
        "immutable": true,
        "type": "Opaque"
    }"#);
}

#[test]
fn deserialize_custom_type() {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    #[serde(untagged)]
    enum Untagged {
        Bool(bool),
        String(String),
        List(Vec<String>),
    }

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct Unit;

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct Newtype(String);

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct Tuple(i32, String);

    #[derive(Debug, PartialEq, serde::Deserialize)]
    struct Custom {
        enums: Vec<CustomEnum>,
        untagged: Vec<Untagged>,
        unit: (),
        unit_struct: Unit,
        newtype: Newtype,
        tuple: (bool, char, String),
        tuple_struct: Tuple,
        array: [u8; 3],
        signed: (i8, i16, i32, i64),
        unsigned: (u8, u16, u32, u64),
        floats: (f32, Vec<f64>),
        some: Option<i32>,
        null: Option<i32>,
        missing: Option<i32>,
        number_keys: std::collections::BTreeMap<i32, String>,
        bool_keys: std::collections::BTreeMap<bool, String>,
        enum_keys: std::collections::BTreeMap<CustomEnum, String>,
        value: serde_json::Value,
    }

    deserialize_same_as_object::<Custom>(r#"{
        "enums": ["Unit", { "Unit": null }, { "Newtype": 1 }, { "Tuple": [1, "a"] }, { "Struct": { "value": 1 } }],
        "untagged": [true, "string", ["a", "b"]],
        "unit": null,
        "unit_struct": null,
        "newtype": "string",
        "tuple": [true, "c", "string"],
        "tuple_struct": [1, "a"],
        "array": [1, 2, 3],
        "signed": [-128, -32768, -2147483648, -9223372036854775808],
        "unsigned": [255, 65535, 4294967295, 18446744073709551615],
        "floats": [0.5, [1, -1, 1.50, 1e3]],
        "some": 1,
        "null": null,
        "number_keys": { "-1": "a", "1": "b" },
        "bool_keys": { "false": "a", "true": "b" },
        "enum_keys": { "Unit": "a" },
        "value": { "z": [null, true, 1, -1, 1.50, "string"], "a": { "nested": {} } }
    }"#);
}

#[cfg(feature = "zeroize")]
#[test]
fn deserialize_raw_value() {
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    #[derive(Debug, serde::Deserialize)]
    struct Custom {
        raw: Box<serde_json::value::RawValue>,
    }

    let input = r#"{"type":"ADDED","object":{"raw":{"a":[1,1.5,"string",null],"b":true}}}"#;
    let actual: meta::WatchEvent<Custom> = serde_json::from_str(input).expect("couldn't deserialize the watch event with RawValue");
    let meta::WatchEvent::Added(Custom { raw }) = actual else { panic!("expected the ADDED watch event but got {actual:?}"); };
    assert_eq!(raw.get(), r#"{"a":[1,1.5,"string",null],"b":true}"#, "RawValue has unexpected JSON");
}

#[test]
fn error_events() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;
    use k8s_openapi::apimachinery::pkg::runtime::RawExtension;

    let status = r#"{"apiVersion":"v1","kind":"Status","code":410,"message":"too old resource version","reason":"Expired","status":"Failure"}"#;
    for input in [
        format!(r#"{{"type":"ERROR","object":{status}}}"#),
        format!(r#"{{"object":{status},"type":"ERROR"}}"#),
    ] {
        let actual: meta::WatchEvent<api::Secret> = serde_json::from_str(&input).unwrap_or_else(|err| panic!("couldn't deserialize {input}: {err}"));
        let expected = meta::WatchEvent::ErrorStatus(serde_json::from_str(status).expect("couldn't deserialize Status"));
        assert_eq!(actual, expected, "{input} should be deserialized as Status");
    }

    for object in [
        r#"{"kind":"Other","code":1,"nested":{"list":[1.50,null]}}"#,
        r#"{"kind":1}"#,
        "{}",
        r#"["Status"]"#,
        r#""Status""#,
        "true",
        "-1",
    ] {
        let input = format!(r#"{{"type":"ERROR","object":{object}}}"#);
        let actual: meta::WatchEvent<api::Secret> = serde_json::from_str(&input).unwrap_or_else(|err| panic!("couldn't deserialize {input}: {err}"));
        let expected = meta::WatchEvent::ErrorOther(RawExtension(serde_json::from_str(object).expect("couldn't deserialize Value")));
        assert_eq!(actual, expected, "{input} should be deserialized as RawExtension");
    }
}

#[test]
fn deserialize_invalid_event() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    let input = r#"{"type":"ADDED","object":{"apiVersion":"v1","kind":"Secret","data":{"key":"b2xk"},"immutable":true}}"#;
    for len in 0..input.len() {
        let input = &input[..len];
        let is_eof = serde_json::from_str::<meta::WatchEvent<api::Secret>>(input).is_err_and(|err| err.is_eof());
        assert!(is_eof, "deserialization of the truncated input {input:?} should fail with the EOF error");
    }

    let input = r#"{"type":"ADDED","object":{"data":{"key":invalid}}}"#;
    let err = serde_json::from_str::<meta::WatchEvent<api::Secret>>(input).expect_err("deserialized the watch event with invalid syntax");
    assert!(err.is_syntax(), "unexpected error for the invalid syntax: {err}");

    for (input, expected) in [
        (r#"{"object":{"apiVersion":"v1","kind":"Secret"}}"#, "missing field `type`"),
        (r#"{"type":"ADDED"}"#, "missing field `object`"),
        (r#"{"type":"ADDED","object":null}"#, "missing field `object`"),
        (
            r#"{"object":{"apiVersion":"v1","kind":"Secret"},"type":"UNKNOWN"}"#,
            "unknown variant `UNKNOWN`, expected one of `ADDED`, `DELETED`, `MODIFIED`, `BOOKMARK`, `ERROR`",
        ),
    ] {
        match serde_json::from_str::<meta::WatchEvent<api::Secret>>(input) {
            Ok(event) => panic!("deserialized the invalid watch event {input} as {event:?}"),
            Err(err) => assert!(err.to_string().starts_with(expected), "unexpected error for {input}: {err}"),
        }
    }
}

#[test]
fn deserialize_invalid_object() {
    use k8s_openapi::api::core::v1 as api;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    fn check<T>(object: &str, expected_value: &str) where T: std::fmt::Debug + serde::de::DeserializeOwned {
        let value: serde_json::Value = serde_json::from_str(object).unwrap_or_else(|err| panic!("couldn't deserialize {object} as Value: {err}"));
        let expected = match serde_json::from_value::<T>(value) {
            Ok(value) => panic!("deserialized the invalid object {object} as {value:?}"),
            Err(err) => err.to_string(),
        };
        assert!(expected.contains(expected_value), "the error for {object} should contain {expected_value}: {expected}");

        let input = format!(r#"{{"type":"ADDED","object":{object}}}"#);
        match serde_json::from_str::<meta::WatchEvent<T>>(&input) {
            Ok(event) => panic!("deserialized the invalid watch event {input} as {event:?}"),
            Err(err) => assert!(err.to_string().starts_with(&expected), "the error for {input} should start with {expected:?}: {err}"),
        }
    }

    check::<api::Pod>(r#"{"kind":"Other"}"#, "Other");
    check::<api::Pod>(r#"{"metadata":{"name":true}}"#, "`true`");
    check::<api::Pod>(r#"{"metadata":{"name":123}}"#, "expected a string");
    check::<api::Pod>(r#"{"metadata":{"name":-1.5}}"#, "expected a string");
    check::<api::Pod>(r#"{"metadata":{"annotations":{"key":true}}}"#, "`true`");
    check::<api::Pod>(r#"{"spec":{"containers":[{"name":["list"]}]}}"#, "sequence");
    check::<api::Pod>(r#"{"spec":{"terminationGracePeriodSeconds":"text"}}"#, "text");
    check::<api::Pod>(r#"{"spec":"text"}"#, "text");
    check::<api::Pod>("[]", "sequence");

    check::<api::Secret>(r#"{"kind":"Other"}"#, "Other");
    check::<api::Secret>(r#"{"immutable":"text"}"#, "text");
    check::<api::Secret>(r#"{"type":true}"#, "`true`");
    check::<api::Secret>(r#"{"metadata":"text"}"#, "text");
    check::<api::Secret>(r#"{"metadata":{"name":true}}"#, "`true`");
    check::<api::Secret>(r#"{"metadata":{"labels":{"key":true}}}"#, "`true`");

    check::<u8>("256", "invalid");
    check::<u8>("-1", "invalid");
    check::<(bool, bool)>("[true]", "invalid length 1");
    check::<(bool, bool)>("[true,true,true]", "invalid length 3");
    check::<CustomEnum>(r#""Other""#, "Other");
    check::<CustomEnum>("true", "`true`");
    check::<CustomEnum>("{}", "map with a single key");
    check::<CustomEnum>(r#"{"Newtype":1,"Struct":{"value":1}}"#, "map with a single key");
    check::<std::collections::BTreeMap<i32, bool>>(r#"{"text":true}"#, "expected key to be a number in quotes");
    check::<std::collections::BTreeMap<bool, bool>>(r#"{"text":true}"#, "text");
}

#[cfg(feature = "zeroize")]
#[test]
fn deserialize_invalid_secret() {
    use k8s_openapi::api::{authentication::v1 as authentication, core::v1 as api};
    use k8s_openapi::apimachinery::pkg::apis::meta::v1 as meta;

    fn check<T>(object: &str) where T: std::fmt::Debug + serde::de::DeserializeOwned {
        for input in [
            format!(r#"{{"type":"ADDED","object":{object}}}"#),
            format!(r#"{{"object":{object},"type":"MODIFIED"}}"#),
        ] {
            let err = match serde_json::from_str::<meta::WatchEvent<T>>(&input) {
                Ok(event) => panic!("deserialized the invalid watch event {input} as {event:?}"),
                Err(err) => err.to_string(),
            };
            for secret in ["1234567890", "sensitive", "true"] {
                assert!(!err.contains(secret), "the error for {input} should not contain {secret}: {err}");
            }
        }
    }

    for value in ["1234567890", "-1234567890.5", "true", r#""sensitive""#, r#"["sensitive"]"#] {
        check::<api::Secret>(&format!(r#"{{"data":{value}}}"#));
        check::<api::Secret>(&format!(r#"{{"stringData":{value}}}"#));
        check::<api::Secret>(&format!(r#"{{"metadata":{{"annotations":{value}}}}}"#));
    }

    for value in ["1234567890", "-1234567890.5", "true", r#"["sensitive"]"#, r#"{"nested":"sensitive"}"#] {
        check::<api::Secret>(&format!(r#"{{"data":{{"key":{value}}}}}"#));
        check::<api::Secret>(&format!(r#"{{"stringData":{{"key":{value}}}}}"#));
        check::<api::Secret>(&format!(r#"{{"metadata":{{"annotations":{{"key":{value}}}}}}}"#));
        check::<authentication::TokenRequest>(&format!(r#"{{"status":{{"token":{value}}}}}"#));
        check::<authentication::TokenReview>(&format!(r#"{{"spec":{{"token":{value}}}}}"#));
    }
}
